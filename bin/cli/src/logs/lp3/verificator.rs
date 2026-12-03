use std::{
	fs::File,
	io::{BufReader, BufWriter, Error as IoError},
	path::{Path, PathBuf},
};

use alloy::{
	contract::Error as ContractError,
	eips::BlockId,
	network::AnyNetwork,
	primitives::{Address, U256},
};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Error as SerdeError;
use thiserror::Error;

use crate::provider::Provider;
use super::{
	sol::LP3::LP3Instance,
	super::{
		log::{Log as RawLog, LogData},
		verify::{Result, Verify},
	},
};

#[derive(Debug, Error)]
pub enum Error {
	#[error("Filesystem error: {0}: {1}")]
	Io(PathBuf, IoError),
	#[error("Serde error: {0}")]
	SerdeError(#[from] SerdeError),
	#[error("Contract error: {0}")]
	ContractError(#[from] ContractError),
	#[error("Invalid LP3 log")]
	InvalidLog,
	#[error("Invalid id, expected {0}, got {1}")]
	InvalidId(U256, U256),
	#[error("Invalid number of events, expected {0}, got {1}")]
	InvalidEvents(U256, U256),
}

#[derive(Debug)]
pub struct Verificator<'a> {
	contract: LP3Instance<&'a Provider, AnyNetwork>,
	state: State,
}

#[derive(Debug, Serialize, Deserialize)]
struct State {
	events: U256,
}

#[async_trait]
impl<'a> Verify<'a> for Verificator<'a>
{

async fn new(
	addr: Address,
	provider: &'a Provider,
	load: &Path,
) -> Result<Self>
{
	let contract = LP3Instance::new(addr, provider);

	let state = if let Ok(file) = File::open(load) {
		serde_json::from_reader(BufReader::new(file))
			.map_err(Error::SerdeError)?
	} else {
		State { events: U256::ZERO }
	};

	Ok(Self { contract, state })
}

async fn flush(&mut self, path: &Path) -> Result<()>
{
	let file = File::create_new(path).map_err(|e| Error::Io(path.into(), e))?;
	serde_json::to_writer(BufWriter::new(file), &self.state)
		.map_err(Error::SerdeError)?;

	Ok(())
}

#[expect(clippy::pattern_type_mismatch, reason = "To avoid using `ref`")]
async fn verify_log(&mut self, log: &RawLog) -> Result<()>
{
	let LogData::Lp3(data) = &log.data else {
		return Err(Error::InvalidLog.into());
	};

	if let Some(id) = data.id && id != self.state.events {
		return Err(Error::InvalidId(self.state.events, id).into());
	}
	self.state.events += U256::ONE;

	Ok(())
}

async fn verify_part(&self, block: BlockId) -> Result<()>
{
	let events = self.contract.m_events().block(block).call().await
		.map_err(Error::ContractError)?;

	if events == self.state.events {
		Ok(())
	} else {
		Err(Error::InvalidEvents(self.state.events, events).into())
	}
}

}
