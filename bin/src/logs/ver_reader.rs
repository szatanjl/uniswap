#![expect(dead_code, reason = "TODO")]

use std::{
	path::{Path, PathBuf},
	result::Result as StdResult,
};

use alloy::primitives::{BlockHash, BlockNumber};
use chrono::NaiveDateTime;
use thiserror::Error;

use super::{
	log::Log,
	path::{Error as FsError, Info},
	reader::Reader,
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
}

pub type Result<T, E = Error> = StdResult<T, E>;

#[derive(Debug)]
pub struct VerReader {
	reader: Reader,
	prev_datetime: NaiveDateTime,
	prev_block_number: BlockNumber,
	prev_block_hash: BlockHash,
}

impl VerReader
{

pub const fn new(reader: Reader) -> Self
{
	Self {
		reader,
		prev_datetime: NaiveDateTime::MIN,
		prev_block_number: 0,
		prev_block_hash: BlockHash::ZERO,
	}
}

pub fn find(dir: &Path, contracts: &[String]) -> Result<Vec<Self>>
{
	Ok(Reader::find(dir, contracts)?.into_iter().map(Self::new).collect())
}

pub fn read(&mut self) -> Result<Option<Log>>
{
	let Some(log) = self.reader.read()? else {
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

	self.prev_datetime = log.datetime;
	self.prev_block_number = log.block_number;
	self.prev_block_hash = log.block_hash;

	Ok(Some(log))
}

pub fn path(&self) -> &Path
{
	self.reader.path()
}

pub const fn info(&self) -> &Info
{
	self.reader.info()
}

}
