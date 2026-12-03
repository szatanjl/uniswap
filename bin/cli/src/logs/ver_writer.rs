use std::{
	fs::{remove_file, rename},
	path::{Path, PathBuf},
	result::Result as StdResult,
};

use alloy::primitives::{BlockHash, BlockNumber};
use chrono::NaiveDateTime;
use thiserror::Error;

use crate::provider::Provider;
use super::{
	log::{Log, LogType},
	lp3::Verificator as Lp3,
	path::{Error as FsError, Info, Part},
	writer::Writer,
	tornado::Verificator as Tornado,
	uniswap3::Verificator as Uniswap3,
	verify::{Error as VerifyError, Verify},
};

const FLUSH_COUNT: u64 = 100;
const FLUSH_THRESHOLD: u64 = 1024 * 1024;

#[derive(Debug, Error)]
pub enum Error {
	#[error("{0}")]
	FsError(#[from] FsError),
	#[error("Invalid log date in {0}: {1}")]
	InvalidDate(PathBuf, Box<Log>),
	#[error("Invalid log address in {0}: {1}")]
	InvalidAddr(PathBuf, Box<Log>),
	#[error("Invalid log order in {0}: {1}")]
	InvalidOrder(PathBuf, Box<Log>),
	#[error("Invalid marker order in {0}: {1}")]
	InvalidMarker(PathBuf, u64),
	#[error("Verification failed in {0}: {1}")]
	Verify(PathBuf, VerifyError),
	#[error("Verification failed in {0}: {1}. log: {2}")]
	VerifyLog(PathBuf, VerifyError, Box<Log>),
}

pub type Result<T, E = Error> = StdResult<T, E>;

#[derive(Debug)]
pub struct VerWriter<'a> {
	writer: &'a mut Writer,
	path: PathBuf,
	verificator: Box<dyn Verify<'a>>,
	fast: bool,
	prev_datetime: NaiveDateTime,
	prev_block_number: BlockNumber,
	prev_block_hash: BlockHash,
	prev_marker: BlockNumber,
	prev_part: Option<Part>,
	flush_count: u64,
}

impl<'a> VerWriter<'a>
{

pub async fn new(
	writer: &'a mut Writer,
	provider: &'a Provider,
	fast: bool,
) -> Result<Self>
{
	let path = if writer.part().is_some() {
		writer.path().with_extension("").with_extension("vtm")
	} else {
		writer.path().with_extension("vtm")
	};

	let load = if writer.path().with_extension("vnw").exists() {
		writer.path().with_extension("vnw")
	} else {
		// FIXME: Recreate .vnw file
		writer.path().with_extension("ver")
	};

	let verificator = match (writer.info().typ, fast) {
		(_, true) => Ok(().boxed()),
		(LogType::Tornado, false) => Tornado::new(
			writer.info().addr,
			provider,
			&load,
		).await.map(Verify::boxed),
		(LogType::Uniswap3, false) => Uniswap3::new(
			writer.info().addr,
			provider,
			&load,
		).await.map(Verify::boxed),
		(LogType::Lp3, false) => Lp3::new(
			writer.info().addr,
			provider,
			&load,
		).await.map(Verify::boxed),
	}.map_err(|e| Error::Verify(writer.path().into(), e))?;

	Ok(Self {
		writer,
		path,
		verificator,
		fast,
		prev_datetime: NaiveDateTime::MIN,
		prev_block_number: 0,
		prev_block_hash: BlockHash::ZERO,
		prev_marker: 0,
		prev_part: None,
		flush_count: FLUSH_COUNT,
	})
}

pub async fn flush(&mut self, new_part: bool) -> Result<()>
{
	let _ = remove_file(self.writer.path().with_extension("vnw"));
	self.writer.flush()?;

	self.verificator.flush(&self.path).await
		.map_err(|e| Error::Verify(self.writer.path().into(), e))?;
	if !self.fast {
		let ext = if new_part { "ver" } else { "vnw" };
		rename(&self.path, self.writer.path().with_extension(ext))
			.map_err(|e| Error::FsError(FsError::Io(self.path.clone(), e)))?;
	}

	Ok(())
}

pub async fn write_log(&mut self, log: &Log) -> Result<()>
{
	let Ok(part) = Part::try_from(log.datetime) else {
		return Err(Error::InvalidDate(self.writer.path().into(), Box::new(log.clone())));
	};
	if log.addr != self.writer.info().addr {
		return Err(Error::InvalidAddr(self.writer.path().into(), Box::new(log.clone())));
	}
	if log.datetime < self.prev_datetime ||
	   log.block_number < self.prev_block_number ||
	   log.block_number <= self.prev_marker {
		return Err(Error::InvalidOrder(self.writer.path().into(), Box::new(log.clone())));
	}

	self.writer.write_log(log)?;

	self.flush_count = self.flush_count.saturating_sub(1);
	let flush = if let Some(prev_part) = self.prev_part && part != prev_part {
		self.flush_count = FLUSH_COUNT;
		Some(true)
	} else if self.flush_count <= 0 && log.block_hash != self.prev_block_hash {
		self.flush_count = FLUSH_COUNT;
		(self.writer.bytes_to_flush()? > FLUSH_THRESHOLD).then_some(false)
	} else {
		None
	};
	if let Some(flush) = flush {
		// FIXME: Using block hash would be better but
		// publicnode doesn't handle block hashes
		self.verificator.verify_part(self.prev_block_number.into()).await
			.map_err(|e| Error::Verify(self.writer.path().into(), e))?;
		self.flush(flush).await?;
	}
	self.prev_part = Some(part);

	if let Err(e) = self.verificator.verify_log(log).await {
		return Err(Error::VerifyLog(self.writer.path().into(), e, Box::new(log.clone())));
	}

	self.prev_datetime = log.datetime;
	self.prev_block_number = log.block_number;
	self.prev_block_hash = log.block_hash;

	Ok(())
}

pub fn write_marker(&mut self, block: BlockNumber) -> Result<()>
{
	if block < self.prev_block_number || block <= self.prev_marker {
		return Err(Error::InvalidMarker(self.writer.path().into(), block));
	}

	self.writer.write_marker(block)?;

	self.prev_marker = block;

	Ok(())
}

pub fn path(&self) -> &Path
{
	self.writer.path()
}

pub const fn info(&self) -> &Info
{
	self.writer.info()
}

}
