use std::{path::Path, result::Result as StdResult};

use alloy::{
	hex::ToHexExt as _,
	primitives::{Address, B256, U256},
};
use alloy_chains::NamedChain;
use reqwest::{Client, Error as ReqwestError};
use serde::Deserialize;
use serde_json::json;
use thiserror::Error;

pub use crate::tornado::{B248, Proof};
use crate::{
	config::Config,
	logs::{FsError, LogData, LogTornado, Reader, Writer},
	tornado::{Error as TornadoError, commitment, proof},
};
use super::download::{Download, Error as DownloadError};

#[derive(Debug, Error)]
pub enum Error {
	#[error("Reqwest error: {0}")]
	Reqwest(#[from] ReqwestError),
	#[error("{0}")]
	Fs(#[from] FsError),
	#[error("{0}")]
	Download(#[from] DownloadError),
	#[error("{0}")]
	Tornado(#[from] TornadoError),
	#[error("Relayer validation failed")]
	InvalidRelayer,
}

pub type Result<T, E = Error> = StdResult<T, E>;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RelayerStatus {
	reward_account: Address,
	tornado_service_fee: f64,
	instances: RelayerStatusInstances,
}

#[derive(Debug, Clone, Deserialize)]
struct RelayerStatusInstances {
	eth: RelayerStatusInstance,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RelayerStatusInstance {
	instance_address: RelayerStatusInstanceAddress,
	symbol: String,
	decimals: u8,
}

#[derive(Debug, Clone, Deserialize)]
struct RelayerStatusInstanceAddress {
	#[serde(rename = "0.1")]
	addr_01: Address,
}

#[derive(Debug, Clone, Deserialize)]
struct RelayerWithdraw {
	id: String,
}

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
) -> Result<Proof>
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

pub async fn tornado_relayer_addr(
	url: &str,
	tornado: Address,
) -> Result<Address>
{
	let url = format!("{}/v1/status", url);
	let res: RelayerStatus = Client::new().get(url)
		.send().await?.error_for_status()?.json().await?;

	if res.tornado_service_fee < 0.0 || res.tornado_service_fee > 0.5 ||
	   res.instances.eth.instance_address.addr_01 != tornado ||
	   res.instances.eth.symbol != "ETH" ||
	   res.instances.eth.decimals != 18 {
		return Err(Error::InvalidRelayer);
	}

	Ok(res.reward_account)
}

#[expect(clippy::too_many_arguments, reason = "Exception")]
pub async fn tornado_relayer_withdraw(
	url: &str,
	tornado: Address,
	recipient: Address,
	relayer: Address,
	fee: U256,
	proof: &Proof,
) -> Result<String>
{

	let json = json!({
		"proof": proof.proof.encode_hex_with_prefix(),
		"contract": tornado.to_string(),
		"args": [
			proof.root.to_string(),
			proof.nullifier_hash.to_string(),
			recipient.to_string(),
			relayer.to_string(),
			fee.to_be_bytes::<32>().encode_hex_with_prefix(),
			B256::ZERO.to_string(),
		],
	});

	let url = format!("{}/v1/tornadoWithdraw", url);
	let res: RelayerWithdraw = Client::new().post(url).json(&json)
		.send().await?.error_for_status()?.json().await?;

	Ok(res.id)
}
