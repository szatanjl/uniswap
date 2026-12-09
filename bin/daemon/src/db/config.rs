use std::{
	collections::HashMap,
	fs::read,
	io::Error as IoError,
	path::{Path, PathBuf},
	result::Result as StdResult,
};

use alloy::{
	primitives::Address,
	providers::transport::TransportError,
	signers::local::{LocalSignerError, PrivateKeySigner},
};
use alloy_chains::NamedChain;
use lettre::{
	AsyncSmtpTransport, Tokio1Executor,
	transport::smtp::Error as SmtpError,
};
use serde::Deserialize;
use thiserror::Error;
use toml::de::Error as TomlError;

use crate::provider::{Provider, provider_new};

#[derive(Debug, Error)]
pub enum Error {
	#[error("Filesystem error: {0}: {1}")]
	Io(PathBuf, IoError),
	#[error("Parsing toml error: {0}: {1}")]
	Toml(PathBuf, TomlError),
	#[error("Privkey error: {0}")]
	Privkey(#[from] LocalSignerError),
	#[error("Smtp error: {0}")]
	Smtp(#[from] SmtpError),
	#[error("Rpc error: {0}")]
	Rpc(#[from] TransportError),
}

pub type Result<T = (), E = Error> = StdResult<T, E>;

#[derive(Debug)]
pub struct Config {
	pub smtp: AsyncSmtpTransport<Tokio1Executor>,
	pub chains: Vec<Chain>,
}

#[derive(Debug)]
pub struct Chain {
	pub name: NamedChain,
	pub rpc: Provider,
	pub lp3: Vec<Address>,
}

#[derive(Debug, Deserialize)]
struct SerdeConfig {
	daemon: SerdeDaemon,
	#[serde(flatten)]
	chains: HashMap<NamedChain, SerdeChain>,
}

#[derive(Debug, Deserialize)]
struct SerdeDaemon {
	privkey: String,
	smtp: String,
}

#[derive(Debug, Deserialize)]
struct SerdeChain {
	rpc: Vec<String>,
	lp3: Vec<Address>,
}

impl Config
{

pub async fn new(path: &Path) -> Result<Self>
{
	let config = read(path).map_err(|e| Error::Io(path.into(), e))?;
	let config: SerdeConfig = toml::from_slice(&config)
		.map_err(|e| Error::Toml(path.into(), e))?;

	let privkey: PrivateKeySigner = config.daemon.privkey.parse()?;
	let smtp = AsyncSmtpTransport::<Tokio1Executor>::from_url(&config.daemon.smtp)?.build();

	let mut chains = Vec::new();
	for (name, chain) in config.chains {
		let rpc = provider_new(&privkey, &chain.rpc).await?;
		chains.push(Chain { name, rpc, lp3: chain.lp3 });
	}

	Ok(Self { smtp, chains })
}

}
