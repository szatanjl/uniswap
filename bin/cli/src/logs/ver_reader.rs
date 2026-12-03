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
	reader::Reader,
	tornado::Verificator as Tornado,
	uniswap3::Verificator as Uniswap3,
	verify::{Error as VerifyError, Verify},
};

#[derive(Debug, Error)]
pub enum Error {
	#[error("{0}")]
	FsError(#[from] FsError),
	#[error("Invalid log address in {0}: {1}")]
	InvalidAddr(PathBuf, Box<Log>),
	#[error("Invalid log date in {0}: {1}")]
	InvalidDate(PathBuf, Box<Log>),
	#[error("Invalid log order in {0}: {1}")]
	InvalidOrder(PathBuf, Box<Log>),
	#[error("Verification failed in {0}: {1}")]
	Verify(PathBuf, VerifyError),
	#[error("Verification failed in {0}: {1}. log: {2}")]
	VerifyLog(PathBuf, VerifyError, Box<Log>),
}

pub type Result<T, E = Error> = StdResult<T, E>;

#[expect(clippy::option_option, reason = "False positive")]
#[derive(Debug)]
pub struct VerReader<'a> {
	reader: &'a mut Reader,
	path: Option<PathBuf>,
	verificator: Box<dyn Verify<'a>>,
	prev_datetime: NaiveDateTime,
	prev_block_number: BlockNumber,
	prev_block_hash: BlockHash,
	prev_part: Option<Option<Part>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Opts {
	pub resume: bool,
	pub save: bool,
}

impl Drop for VerReader<'_>
{

fn drop(&mut self)
{
	if let Some(path) = self.path.as_deref() {
		let _ = remove_file(path);
	}
}

}

impl<'a> VerReader<'a>
{

pub async fn new(
	reader: &'a mut Reader,
	provider: &'a Provider,
	opts: Opts,
) -> Result<Self>
{
	let path = opts.save.then(|| if reader.part().is_some() {
		reader.path().with_extension("").with_extension("vtm")
	} else {
		reader.path().with_extension("vtm")
	});

	if opts.resume && reader.path().with_extension("ver").exists() &&
	   let Some(mut prev_part) = reader.part() {
		while reader.next()? && reader.path().with_extension("ver").exists() {
			// SAFETY: Part is for sure Some() here
			prev_part = unsafe { reader.part().unwrap_unchecked() };
		}
		reader.seek(prev_part)?;
	}

	let load = reader.path().with_extension("ver");
	let verificator = match reader.info().typ {
		LogType::Tornado => Tornado::new(
			reader.info().addr,
			provider,
			&load,
		).await.map(Verify::boxed),
		LogType::Uniswap3 => Uniswap3::new(
			reader.info().addr,
			provider,
			&load,
		).await.map(Verify::boxed),
		LogType::Lp3 => Lp3::new(
			reader.info().addr,
			provider,
			&load,
		).await.map(Verify::boxed),
	}.map_err(|e| Error::Verify(reader.path().into(), e))?;

	Ok(Self {
		reader,
		path,
		verificator,
		prev_datetime: NaiveDateTime::MIN,
		prev_block_number: 0,
		prev_block_hash: BlockHash::ZERO,
		prev_part: None,
	})
}

pub async fn read(&mut self) -> Result<Option<Log>>
{
	let log = self.reader.read()?;

	let part = log.as_ref().map(|_| self.reader.part());
	if self.prev_part.is_some() && part != self.prev_part {
		// FIXME: Using block hash would be better but
		// publicnode doesn't handle block hashes
		self.verificator.verify_part(self.prev_block_number.into()).await
			.map_err(|e| Error::Verify(self.reader.path().into(), e))?;
		self.flush(log.is_none()).await?;
	}
	self.prev_part = part;

	let Some(log) = log else {
		return Ok(None);
	};

	if log.addr != self.reader.info().addr {
		return Err(Error::InvalidAddr(self.reader.path().into(), Box::new(log)));
	}
	if let Some(part) = self.reader.part() && part != log.datetime {
		return Err(Error::InvalidDate(self.reader.path().into(), Box::new(log)));
	}
	if log.datetime < self.prev_datetime ||
	   log.block_number < self.prev_block_number {
		return Err(Error::InvalidOrder(self.reader.path().into(), Box::new(log)));
	}

	if let Err(e) = self.verificator.verify_log(&log).await {
		return Err(Error::VerifyLog(self.reader.path().into(), e, Box::new(log)));
	}

	self.prev_datetime = log.datetime;
	self.prev_block_number = log.block_number;
	self.prev_block_hash = log.block_hash;

	Ok(Some(log))
}

pub fn path(&self) -> &Path
{
	self.reader.path()
}

#[expect(dead_code, reason = "For completeness")]
pub const fn info(&self) -> &Info
{
	self.reader.info()
}

pub fn part(&self) -> Option<Part>
{
	self.reader.part()
}

pub fn last(&self) -> Option<Part>
{
	self.reader.last()
}

async fn flush(&mut self, eof: bool) -> Result<()>
{
	let Some(path) = self.path.as_deref() else {
		return Ok(());
	};

	self.verificator.flush(path).await
		.map_err(|e| Error::Verify(self.reader.path().into(), e))?;

	if eof {
		rename(path, self.reader.path().with_extension("vnw"))
			.map_err(|e| Error::FsError(FsError::Io(path.into(), e)))?;
	} else {
		let _ = remove_file(self.reader.path().with_extension("vnw"));
		let _ = remove_file(self.reader.path().with_extension("ver"));
		rename(path, self.reader.path().with_extension("ver"))
			.map_err(|e| Error::FsError(FsError::Io(path.into(), e)))?;
	}

	Ok(())
}

}
