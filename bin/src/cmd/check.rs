use std::{path::Path, result::Result as StdResult};

use thiserror::Error;

use crate::logs::{VerReader, VerifyError};

#[derive(Debug, Error)]
pub enum Error {
	#[error("{0}")]
	VerifyError(#[from] VerifyError),
}

pub type Result<T, E = Error> = StdResult<T, E>;

pub fn check(dir: &Path, contracts: &[String]) -> Result<()>
{
	let mut readers = VerReader::find(dir, contracts)?;

	for reader in &mut readers {
		while reader.read()?.is_some() {}
	}

	Ok(())
}
