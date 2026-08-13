use std::{
	collections::HashMap,
	mem::take,
	path::{Path, PathBuf},
	result::Result as StdResult,
};

use alloy::{
	network::AnyNetwork,
	primitives::Address,
	providers::{
		Identity, Provider as _, ProviderBuilder, RootProvider,
		fillers::{FillProvider, JoinFill, RecommendedFillers},
		transport::TransportError,
	},
	rpc::types::{Filter, FilterBlockOption},
};

use alloy_chains::NamedChain;
use futures::future::try_join_all;
use thiserror::Error;

use crate::logs::{DecodeError, FsError, Log, Writer};

const CHUNK_SIZE: u64 = 10000;
const FLUSH_COUNT: u64 = 100;
const FLUSH_THRESHOLD: u64 = 1024 * 1024;

const APIKEY: &str = "<token>";

#[derive(Debug, Error)]
pub enum Error {
	#[error("Transport error: {0}")]
	TransportError(#[from] TransportError),
	#[error("{0}")]
	DecodeError(#[from] DecodeError),
	#[error("{0}")]
	FsError(#[from] FsError),
	#[error("Unsupported chain: {0}")]
	UnsupportedChain(NamedChain),
	#[error("Log for unknown address: {0:?}")]
	UnknownAddress(Box<Log>),
	#[error("Error downloading logs: {0} (files: {1:#?})")]
	GetLogs(TransportError, Vec<PathBuf>),
}

pub type Result<T, E = Error> = StdResult<T, E>;

#[derive(Debug)]
struct Download<'a> {
	provider: Provider,
	last_block: u64,

	filter: Filter,
	writers: HashMap<Address, &'a mut Writer>,
	flush_count: u64,
}

type Filler = JoinFill<Identity, <AnyNetwork as RecommendedFillers>::RecommendedFillers>;
type Provider = FillProvider<Filler, RootProvider<AnyNetwork>, AnyNetwork>;

impl<'a> Download<'a>
{

#[expect(clippy::wildcard_enum_match_arm, reason = "False positive")]
async fn new(chain: NamedChain) -> Result<Self>
{
	let prefix = match chain {
		NamedChain::Mainnet => "ethereum",
		NamedChain::Arbitrum => "arbitrum-one",
		chain => return Err(Error::UnsupportedChain(chain)),
	};
	let rpc = format!("https://{}-rpc.publicnode.com/{}", prefix, APIKEY);
	let provider = ProviderBuilder::new_with_network().connect(&rpc).await?;
	let last_block = provider.get_block_number().await?;

	Ok(Self {
		provider,
		last_block,
		filter: Filter::new(),
		writers: HashMap::new(),
		flush_count: FLUSH_COUNT,
	})
}

fn add_writer(&mut self, writer: &'a mut Writer)
{
	self.filter.address.insert(writer.info().addr);
	self.filter.topics[0] = take(&mut self.filter.topics[0])
		.extend(writer.info().typ.events().to_owned());

	self.writers.insert(writer.info().addr, writer);
}

async fn download(
	&mut self,
	first_block: u64,
	last_block: Option<u64>,
) -> Result<()>
{
	let last_block = last_block.unwrap_or(u64::MAX).min(self.last_block);
	let mut block = first_block.div_ceil(CHUNK_SIZE) * CHUNK_SIZE;

	if first_block <= block && first_block < last_block {
		self.download_chunk(first_block, block).await?;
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
	from_block: u64,
	to_block: u64,
) -> Result<()>
{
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
	self.write_logs(&logs, to_block)?;
	self.flush_logs()?;

	Ok(())
}

fn write_logs(
	&mut self,
	logs: &[Log],
	last_block: u64,
) -> Result<()>
{
	for log in logs {
		let Some(writer) = self.writers.get_mut(&log.addr) else {
			return Err(Error::UnknownAddress(Box::new(log.clone())));
		};
		writer.write_log(log)?;
	}

	for writer in self.writers.values_mut() {
		writer.write_marker(last_block)?;
	}

	Ok(())
}

fn flush_logs(&mut self) -> Result<()>
{
	self.flush_count -= 1;
	if self.flush_count > 0 {
		return Ok(());
	}
	self.flush_count = FLUSH_COUNT;

	for writer in self.writers.values_mut() {
		if writer.bytes_to_flush()? > FLUSH_THRESHOLD {
			writer.flush()?;
		}
	}

	Ok(())
}

}

pub async fn download(dir: &Path, contracts: &[String]) -> Result<()>
{
	let mut writers = Writer::find(dir, contracts)?;
	writers.sort_unstable_by_key(|writer| {
		(writer.info().chain, writer.info().typ, writer.last_block())
	});

	let mut len = 1_u8;
	let chunks = writers.chunk_by_mut(|prev, writer| {
		if len < 8 &&
		   prev.info().chain == writer.info().chain &&
		   prev.info().typ == writer.info().typ {
			len += 1;
			true
		} else {
			len = 1;
			false
		}
	});

	try_join_all(chunks.map(download_chunk)).await?;

	Ok(())
}

async fn download_chunk(writers: &mut [Writer]) -> Result<()>
{
	let Some(first) = writers.first() else {
		return Ok(());
	};

	let mut download = Download::new(first.info().chain).await?;

	let mut writers = writers.iter_mut().peekable();
	while let Some(writer) = writers.next() {
		let from_block = writer.last_block() + 1;
		let to_block = writers.peek().map(|writer| writer.last_block());
		download.add_writer(writer);
		download.download(from_block, to_block).await?;
	}

	Ok(())
}
