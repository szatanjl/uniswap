use std::{
	path::{Path, PathBuf},
	result::Result as StdResult,
};

use alloy::primitives::{BlockHash, BlockNumber};
use chrono::NaiveDateTime;
use thiserror::Error;

use crate::provider::Provider;
use super::{
	log::{Log, LogType},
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
	verificator: Box<dyn Verify<'a>>,
	prev_datetime: NaiveDateTime,
	prev_block_number: BlockNumber,
	prev_block_hash: BlockHash,
	prev_part: Option<Option<Part>>,
}

impl<'a> VerReader<'a>
{

pub async fn new(
	reader: &'a mut Reader,
	provider: &'a Provider,
) -> Result<Self>
{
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
		LogType::Lp3 => unimplemented!("Cannot verify log type: lp3"),
	}.map_err(|e| Error::Verify(reader.path().into(), e))?;

	Ok(Self {
		reader,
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

#[expect(dead_code, reason = "For completeness")]
pub fn path(&self) -> &Path
{
	self.reader.path()
}

#[expect(dead_code, reason = "For completeness")]
pub const fn info(&self) -> &Info
{
	self.reader.info()
}

}
