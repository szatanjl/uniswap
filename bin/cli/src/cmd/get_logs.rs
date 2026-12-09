use std::{path::Path, result::Result as StdResult, slice};

use alloy::{
	network::AnyNetwork,
	primitives::BlockNumber,
	providers::{Provider as _, ProviderBuilder, transport::TransportError},
	rpc::types::Filter,
};
use thiserror::Error;

use crate::{
	config::Config,
	logs::{DecodeError, FsError, Log, LogPath},
	provider::provider_new,
};

#[derive(Debug, Error)]
pub enum Error {
	#[error("Transport error: {0}")]
	Transport(#[from] TransportError),
	#[error("Decode error: {0}")]
	Decode(#[from] DecodeError),
	#[error("Filesystem error: {0}")]
	Fs(#[from] FsError),
}

pub type Result<T, E = Error> = StdResult<T, E>;

#[expect(clippy::print_stdout, reason = "Print logs to stdout")]
#[expect(clippy::too_many_arguments, reason = "Exception")]
pub async fn get_logs(
	config: &Config,
	dir: &Path,
	contract: String,
	from_block: BlockNumber,
	to_block: BlockNumber,
) -> Result<()>
{
	let paths = LogPath::find(dir, slice::from_ref(&contract))?;
	let Some(info) = paths.first().map(LogPath::info) else {
		return Err(Error::Fs(FsError::Invalid(contract)));
	};

	let Some(rpcs) = config.rpcs.get(&info.chain) else {
		let err = format!("Unsupported chain: {}", info.chain);
		return Err(TransportError::local_usage_str(&err).into());
	};

	let provider = provider_new(config, info.chain).await?;
	let publicnode = ProviderBuilder::new_with_network::<AnyNetwork>()
		.connect(&rpcs.publicnode).await?;
	let drpc = ProviderBuilder::new_with_network::<AnyNetwork>()
		.connect(&rpcs.drpc).await?;

	let filter = Filter::new()
		.address(info.addr)
		.event_signature(info.typ.events().to_owned())
		.from_block(from_block)
		.to_block(to_block);

	let logs = publicnode.get_logs(&filter).await?;
	println!("\nPUBLICNODE\n---");
	let logs = Log::decode_vec(logs, &provider).await?;
	for log in logs {
		println!("{}", log);
	}

	let logs = drpc.get_logs(&filter).await?;
	println!("\nDRPC\n---");
	let logs = Log::decode_vec(logs, &provider).await?;
	for log in logs {
		println!("{}", log);
	}

	Ok(())
}
