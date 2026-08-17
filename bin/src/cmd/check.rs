use std::{path::Path, result::Result as StdResult};

use thiserror::Error;

use crate::logs::{FsError, Reader};

#[derive(Debug, Error)]
pub enum Error {
	#[error("{0}")]
	FsError(#[from] FsError),
}

pub type Result<T, E = Error> = StdResult<T, E>;

pub fn check(dir: &Path, contracts: &[String]) -> Result<()>
{
	let mut readers = Reader::find(dir, contracts)?;

	for reader in &mut readers {
		while reader.read()?.is_some() {}
	}

	Ok(())
}
