use std::{path::Path, result::Result as StdResult};

use alloy::primitives::{Address, B256, U256};
use alloy_chains::NamedChain;
use thiserror::Error;

pub use crate::tornado::B248;
use crate::{
	config::Config,
	logs::{FsError, LogData, LogTornado, Reader, Writer},
	tornado::{Error as TornadoError, commitment, proof},
};
use super::download::{Download, Error as DownloadError};

#[derive(Debug, Error)]
pub enum Error {
	#[error("{0}")]
	Fs(#[from] FsError),
	#[error("{0}")]
	Download(#[from] DownloadError),
	#[error("{0}")]
	Tornado(#[from] TornadoError),
}

pub type Result<T, E = Error> = StdResult<T, E>;

pub fn tornado_commitment(nullifier: B248, secret: B248) -> Result<B256>
{
	Ok(commitment(nullifier, secret)?)
}

#[expect(clippy::too_many_arguments, reason = "Exception")]
pub async fn tornado_proof(
	config: Option<&Config>,
	dir: &Path,
	chain: NamedChain,
	tornado: Address,
	nullifier: B248,
	secret: B248,
	recipient: Address,
	relayer_fee: Option<(Address, U256)>,
) -> Result<Vec<u8>>
{
	if let Some(config) = config {
		let mut writer = Writer::find_by_addr(dir, chain, tornado)?;
		let mut download = Download::new(
			config,
			writer.info().chain,
			writer.last_block(),
			true,
		).await?;
		let from_block = writer.last_block() + 1;
		download.add_writer(&mut writer).await?;
		download.download(from_block, None).await?;
	}

	let mut reader = Reader::find_by_addr(dir, chain, tornado)?;
	let mut commitments = Vec::new();
	while let Some(log) = reader.read()? {
		if let LogData::Tornado(LogTornado::Deposit { commitment, ..  }) = log.data {
			commitments.push(commitment);
		}
	}

	Ok(proof(commitments, nullifier, secret, recipient, relayer_fee)?)
}
