#![expect(dead_code, reason = "TODO")]

use std::{
	collections::HashMap,
	fs::read,
	io::Error as IoError,
	path::{Path, PathBuf},
	result::Result as StdResult,
};

use alloy::primitives::{Address, U256};
use alloy_chains::NamedChain;
use serde::Deserialize;
use thiserror::Error;
use toml::de::Error as TomlError;

#[derive(Debug, Error)]
pub enum Error {
	#[error("Filesystem error: {0}: {1}")]
	Io(PathBuf, IoError),
	#[error("Parsing toml error: {0}: {1}")]
	Toml(PathBuf, TomlError),
}

pub type Result<T, E = Error> = StdResult<T, E>;

#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "SerdeConfig")]
pub struct Config {
	pub privkey: U256,
	pub smtp: String,
	pub chains: Vec<Chain>,
}

#[derive(Debug, Clone, Deserialize)]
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
	let chains = config.chains.into_iter().map(|(name, chain)| {
		Chain {
			name,
			rpc: chain.rpc,
			lp3: chain.lp3,
		}
	}).collect();

	Ok(Self {
		privkey: config.daemon.privkey,
		smtp: config.daemon.smtp,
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
