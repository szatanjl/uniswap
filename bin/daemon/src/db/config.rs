use std::{
	collections::HashMap,
	fs::read,
	io::Error as IoError,
	path::{Path, PathBuf},
	result::Result as StdResult,
};

use alloy::primitives::{Address, U256};
use alloy_chains::NamedChain;
use lettre::{
	AsyncSmtpTransport, Tokio1Executor,
	transport::smtp::Error as SmtpError,
};
use serde::Deserialize;
use thiserror::Error;
use toml::de::Error as TomlError;

#[derive(Debug, Error)]
pub enum Error {
	#[error("Filesystem error: {0}: {1}")]
	Io(PathBuf, IoError),
	#[error("Parsing toml error: {0}: {1}")]
	Toml(PathBuf, TomlError),
	#[error("Smtp error: {0}")]
	Smtp(#[from] SmtpError),
}

pub type Result<T = (), E = Error> = StdResult<T, E>;

#[derive(Debug, Deserialize)]
#[serde(try_from = "SerdeConfig")]
pub struct Config {
	pub privkey: U256,
	pub smtp: AsyncSmtpTransport<Tokio1Executor>,
	pub chains: Vec<Chain>,
}

#[derive(Debug)]
pub struct Chain {
	pub name: NamedChain,
	pub rpc: Vec<String>,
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
	privkey: U256,
	smtp: String,
}

#[derive(Debug, Deserialize)]
struct SerdeChain {
	rpc: Vec<String>,
	lp3: Vec<Address>,
}

impl TryFrom<SerdeConfig> for Config
{

type Error = Error;

fn try_from(config: SerdeConfig) -> Result<Self, Self::Error>
{
	let smtp = AsyncSmtpTransport::<Tokio1Executor>::from_url(&config.daemon.smtp)?.build();

	let chains = config.chains.into_iter().map(|(name, chain)| {
		Chain {
			name,
			rpc: chain.rpc,
			lp3: chain.lp3,
		}
	}).collect();

	Ok(Self {
		privkey: config.daemon.privkey,
		smtp,
		chains,
	})
}

}

impl Config
{

pub fn new(path: &Path) -> Result<Self>
{
	let config = read(path).map_err(|e| Error::Io(path.into(), e))?;
	toml::from_slice(&config).map_err(|e| Error::Toml(path.into(), e))
}

}
