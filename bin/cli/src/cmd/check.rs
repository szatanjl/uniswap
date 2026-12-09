use std::{path::Path, result::Result as StdResult};

use alloy::providers::transport::TransportError;
use futures::{StreamExt as _, TryStreamExt as _, stream};
use thiserror::Error;

pub use crate::logs::VerReaderOpts as Opts;
use crate::{
	config::Config,
	log::{Log, info},
	logs::{FsError, Part, Reader, VerReader, VerReaderError},
	provider::provider_new,
};

const BATCH_SIZE: usize = 8;
const LOG_COUNT: usize = 1000;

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

	let provider = provider_new(config, first.info().chain).await?;
	let readers = stream::iter(readers).map(Ok);

	readers.try_for_each_concurrent(BATCH_SIZE, async |reader| {
		let log = Log::new();
		let mut log_count = 0;

		let mut ver_reader = VerReader::new(reader, &provider, opts).await?;
		while ver_reader.read().await?.is_some() {
			if log_count % LOG_COUNT == 0 {
				info!(@log, "Check {}: {}/{}: {}",
					ver_reader.path().display(),
					ver_reader.part().unwrap_or(Part::MIN).as_str(),
					ver_reader.last().unwrap_or(Part::MIN).as_str(),
					log_count,
				);
			}
			log_count += 1;
		}

		Ok(())
	}).await
}
