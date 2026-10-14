use std::{
	collections::HashMap,
	fs::read,
	io::Error as IoError,
	path::{Path, PathBuf},
	result::Result as StdResult,
};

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
#[serde(try_from = "ConfigSerde")]
pub struct Config {
	pub rpcs: HashMap<NamedChain, Rpcs>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Rpcs {
	pub default: String,
	pub publicnode: String,
	pub alchemy: String,
	pub drpc: String,
}

#[derive(Debug, Deserialize)]
struct ConfigSerde {
	rpc_endpoints: HashMap<String, String>,
}

impl TryFrom<ConfigSerde> for Config
{

type Error = Error;

fn try_from(config: ConfigSerde) -> Result<Self, Self::Error>
{
	let mut rpcs: HashMap<NamedChain, Rpcs> = HashMap::new();

	for (name, url) in config.rpc_endpoints {
		if let Some(chain) = name.strip_suffix("_p") &&
		   let Ok(chain) = chain.parse() {
			rpcs.entry(chain).or_default().publicnode = url;
		} else if let Some(chain) = name.strip_suffix("_a") &&
		          let Ok(chain) = chain.parse() {
			rpcs.entry(chain).or_default().alchemy = url;
		} else if let Some(chain) = name.strip_suffix("_d") &&
		          let Ok(chain) = chain.parse() {
			rpcs.entry(chain).or_default().drpc = url;
		} else if let Ok(chain) = name.parse() {
			rpcs.entry(chain).or_default().default = url;
		} else {
			// Skip unrecognized rpc endpoints
		}
	}

	Ok(Self { rpcs })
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
