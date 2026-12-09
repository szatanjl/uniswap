use std::{
	collections::HashMap,
	mem::{take, transmute},
	path::{Path, PathBuf},
	result::Result as StdResult,
};

use alloy::{
	primitives::{Address, BlockNumber},
	providers::{Provider as _, transport::TransportError},
	rpc::types::{Filter, FilterBlockOption},
};

use alloy_chains::NamedChain;
use futures::{StreamExt as _, TryStreamExt as _, stream};
use thiserror::Error;

use crate::{
	config::Config,
	log::{Log as Logger, info},
	logs::{DecodeError, FsError, Log, VerWriter, VerWriterError, Writer},
	provider::{Provider, provider_new},
};
use super::progress::Progress;

const MAX_CONTRACTS_PER_PROVIDER: usize = 8;
const THREADS: usize = 8;
const CHUNK_SIZE: u64 = 10000;

#[derive(Debug, Error)]
pub enum Error {
	#[error("Transport error: {0}")]
	TransportError(#[from] TransportError),
	#[error("{0}")]
	DecodeError(#[from] DecodeError),
	#[error("{0}")]
	FsError(#[from] FsError),
	#[error("{0}")]
	VerWriterError(#[from] VerWriterError),
	#[error("Log for unknown address: {0:?}")]
	UnknownAddress(Box<Log>),
	#[error("Error downloading logs: {0} (files: {1:#?})")]
	GetLogs(TransportError, Vec<PathBuf>),
}

pub type Result<T, E = Error> = StdResult<T, E>;

#[derive(Debug)]
pub struct Download<'a> {
	provider: Provider,
	last_block: BlockNumber,
	fast: bool,

	filter: Filter,
	writers: HashMap<Address, VerWriter<'a>>,

	chain: NamedChain,
	progress: Progress,
	log: Logger,
}

impl<'a> Download<'a>
{

pub async fn new(
	config: &Config,
	chain: NamedChain,
	first_block: BlockNumber,
	fast: bool,
) -> Result<Self>
{
	let provider = provider_new(config, chain).await?;
	let last_block = provider.get_block_number().await?;
	let progress = Progress::new(first_block, last_block);

	Ok(Self {
		provider, last_block, fast,
		filter: Filter::new(), writers: HashMap::new(),
		chain, progress, log: Logger::new(),
	})
}

pub async fn add_writer(&mut self, writer: &'a mut Writer) -> Result<()>
{
	self.filter.address.insert(writer.info().addr);
	self.filter.topics[0] = take(&mut self.filter.topics[0])
		.extend(writer.info().typ.events().to_owned());

	// SAFETY: Self-referential struct
	let provider: &'static Provider = unsafe { transmute(&self.provider) };
	let writer = VerWriter::new(writer, provider, self.fast).await?;
	self.writers.insert(writer.info().addr, writer);

	Ok(())
}

pub async fn download(
	&mut self,
	first_block: BlockNumber,
	last_block: Option<BlockNumber>,
) -> Result<()>
{
	let last_block = last_block.unwrap_or(BlockNumber::MAX).min(self.last_block);
	let mut block = first_block.div_ceil(CHUNK_SIZE) * CHUNK_SIZE;

	if first_block < last_block {
		self.download_chunk(first_block, block.min(last_block)).await?;
	}
	while block + CHUNK_SIZE <= last_block {
		self.download_chunk(block + 1, block + CHUNK_SIZE).await?;
		block += CHUNK_SIZE;
	}
	if block < last_block {
		self.download_chunk(block + 1, last_block).await?;
	}

	Ok(())
}

async fn download_chunk(
	&mut self,
	from_block: BlockNumber,
	to_block: BlockNumber,
) -> Result<()>
{
	info!(@self.log, "Downloading logs for {}#{:02}: {} - {} ({})",
		self.chain, self.log.id(), from_block, to_block,
		self.progress.progress(from_block));

	self.filter.block_option = FilterBlockOption::Range {
		from_block: Some(from_block.into()),
		to_block: Some(to_block.into()),
	};
	let logs = self.provider.get_logs(&self.filter).await.map_err(|e| {
		let paths = self.writers.values()
			.map(|writer| writer.path().into()).collect();
		Error::GetLogs(e, paths)
	})?;
	let logs = Log::decode_vec(logs, &self.provider).await?;
	self.write_logs(&logs, to_block).await?;

	Ok(())
}

async fn write_logs(
	&mut self,
	logs: &[Log],
	last_block: BlockNumber,
) -> Result<()>
{
	for log in logs {
		let Some(writer) = self.writers.get_mut(&log.addr) else {
			return Err(Error::UnknownAddress(Box::new(log.clone())));
		};
		writer.write_log(log).await?;
	}

	for writer in self.writers.values_mut() {
		writer.write_marker(last_block)?;
	}

	Ok(())
}

}

pub async fn download(
	config: &Config,
	dir: &Path,
	contracts: &[String],
	fast: bool,
) -> Result<()>
{
	let mut writers = Writer::find(dir, contracts)?;
	writers.sort_unstable_by_key(|writer| {
		(writer.info().chain, writer.info().typ, writer.last_block())
	});

	let mut len = 1;
	let chunks = writers.chunk_by_mut(|prev, writer| {
		if len < MAX_CONTRACTS_PER_PROVIDER &&
		   prev.info().chain == writer.info().chain &&
		   prev.info().typ == writer.info().typ {
			len += 1;
			true
		} else {
			len = 1;
			false
		}
	});

	stream::iter(chunks).map(Ok).try_for_each_concurrent(
		THREADS,
		|writers| download_chunk(config, writers, fast),
	).await?;

	Ok(())
}

async fn download_chunk(
	config: &Config,
	writers: &mut [Writer],
	fast: bool,
) -> Result<()>
{
	let Some(first) = writers.first() else {
		return Ok(());
	};

	let mut download = Download::new(
		config,
		first.info().chain,
		first.last_block(),
		fast,
	).await?;

	let mut writers = writers.iter_mut().peekable();
	while let Some(writer) = writers.next() {
		let from_block = writer.last_block() + 1;
		let to_block = writers.peek().map(|writer| writer.last_block());
		download.add_writer(writer).await?;
		download.download(from_block, to_block).await?;
	}

	Ok(())
}
