use std::{
	io::Error as IoError,
	fs::create_dir_all,
	path::{Path, PathBuf},
	result::Result as StdResult,
};

use alloy::primitives::{Address, U256};
use alloy_chains::NamedChain;
use lettre::{AsyncSmtpTransport, Tokio1Executor};
use thiserror::Error;

use super::{
	config::{Config, Chain as ConfigChain},
	date::{DateFile, Error as DateError},
};

#[derive(Debug, Error)]
pub enum Error {
	#[error("Filesystem error: {0}: {1}")]
	Io(PathBuf, IoError),
	#[error("Date error: {0}")]
	Date(#[from] DateError),
}

pub type Result<T = (), E = Error> = StdResult<T, E>;

#[derive(Debug)]
pub struct Db {
	pub privkey: U256,
	pub smtp: AsyncSmtpTransport<Tokio1Executor>,
	pub chains: Vec<Chain>,
	pub report_errors: DateFile,
	pub report_summary: DateFile,
	pub last_error: DateFile,
}

#[expect(dead_code, reason = "TODO")]
#[derive(Debug)]
pub struct Chain {
	pub name: NamedChain,
	pub rpc: Vec<String>,
	pub lp3: Vec<(Address, DateFile)>,
}

impl Db
{

pub fn new(config: Config, dir: &Path) -> Result<Self>
{
	create_dir_all(dir).map_err(|e| Error::Io(dir.into(), e))?;

	let report_errors = DateFile::new(dir.join("report_errors"))?;
	let report_summary = DateFile::new(dir.join("report_summary"))?;
	let last_error = DateFile::new(dir.join("last_error"))?;

	let mut chains = Vec::new();
	for chain in config.chains {
		chains.push(Chain::new(chain, dir)?);
	}

	Ok(Self {
		privkey: config.privkey, smtp: config.smtp, chains,
		report_errors, report_summary, last_error,
	})
}

}

impl Chain
{

fn new(chain: ConfigChain, dir: &Path) -> Result<Self>
{
	let dir = dir.join("lp3").join(chain.name.as_str());
	create_dir_all(&dir).map_err(|e| Error::Io(dir.clone(), e))?;

	let mut lp3 = Vec::new();
	for addr in &chain.lp3 {
		let date = DateFile::new(dir.join(addr.to_string()))?;
		lp3.push((*addr, date));
	}

	Ok(Self { name: chain.name, rpc: chain.rpc, lp3 })
}

}
