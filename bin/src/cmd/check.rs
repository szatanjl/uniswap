use std::{path::Path, result::Result as StdResult};

use alloy::providers::transport::TransportError;
use futures::{StreamExt as _, TryStreamExt as _, stream};
use thiserror::Error;

pub use crate::logs::VerReaderOpts as Opts;
use crate::{
	config::Config,
	logs::{FsError, Reader, VerReader, VerReaderError},
	provider::Provider,
};

const BATCH_SIZE: usize = 8;

#[derive(Debug, Error)]
pub enum Error {
	#[error("Transport error: {0}")]
	Transport(#[from] TransportError),
	#[error("{0}")]
	Fs(#[from] FsError),
	#[error("{0}")]
	Verify(#[from] VerReaderError),
}

pub type Result<T, E = Error> = StdResult<T, E>;

pub async fn check(
	config: &Config,
	dir: &Path,
	contracts: &[String],
	opts: Opts,
) -> Result<()>
{
	let mut readers = Reader::find(dir, contracts)?;
	readers.sort_unstable_by_key(|reader| reader.info().chain);

	let chunks = readers.chunk_by_mut(|prev, reader| {
		prev.info().chain == reader.info().chain
	});

	for readers in chunks {
		check_chunk(config, readers, opts).await?;
	}

	Ok(())
}

async fn check_chunk(
	config: &Config,
	readers: &mut [Reader],
	opts: Opts,
) -> Result<()>
{
	let Some(first) = readers.first() else {
		return Ok(());
	};

	let provider = Provider::new(config, first.info().chain).await?;
	let readers = stream::iter(readers).map(Ok);

	readers.try_for_each_concurrent(BATCH_SIZE, async |reader| {
		let mut ver_reader = VerReader::new(reader, &provider, opts).await?;
		while ver_reader.read().await?.is_some() {}
		Ok(())
	}).await
}
