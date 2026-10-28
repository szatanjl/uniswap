use std::{
	fs::File,
	io::{BufReader, BufWriter, Error as IoError},
	path::{Path, PathBuf},
};

use alloy::{
	contract::Error as ContractError,
	eips::BlockId,
	network::AnyNetwork,
	primitives::{Address, B256, U256, b256},
	providers::{Provider as _, transport::TransportError},
};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Error as SerdeError;
use thiserror::Error;

use crate::provider::Provider;
use super::{
	log::Log,
	sol::ITornado::ITornadoInstance,
	super::{
		log::{Log as RawLog, LogData},
		verify::{Result, Verify},
	},
};

const FR_MODULUS: B256 = b256!("0x30644e72e131a029b85045b68181585d2833e84879b9709143e1f593f0000001");

#[derive(Debug, Error)]
pub enum Error {
	#[error("Filesystem error: {0}: {1}")]
	Io(PathBuf, IoError),
	#[error("Serde error: {0}")]
	SerdeError(#[from] SerdeError),
	#[error("Transport error: {0}")]
	TransportError(#[from] TransportError),
	#[error("Contract error: {0}")]
	ContractError(#[from] ContractError),
	#[error("Invalid Tornado log")]
	InvalidLog,
	#[error("Invalid index on deposit, expected {0}, got {1}")]
	InvalidDepositIndex(u32, u32),
	#[error("Invalid deposit commitment: {0}, index: {1}")]
	InvalidDepositCommitment(B256, u32),
	#[error("Invalid withdrawal nullifier hash: {0}")]
	InvalidWithdrawalNullifierHash(B256),
	#[error("Wrong balance (deposits - withdrawals), expected {0}, got {1}")]
	InvalidBalance(U256, u32),
}

#[derive(Debug)]
pub struct Verificator<'a> {
	contract: ITornadoInstance<&'a Provider, AnyNetwork>,
	state: State,
}

#[derive(Debug, Serialize, Deserialize)]
struct State {
	denomination: U256,
	deposits: u32,
	withdrawals: u32,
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
	let contract = ITornadoInstance::new(addr, provider);

	let state = if let Ok(file) = File::open(load) {
		serde_json::from_reader(BufReader::new(file))
			.map_err(Error::SerdeError)?
	} else {
		let denomination = contract.denomination().call().await
			.map_err(Error::ContractError)?;
		State { denomination, deposits: 0, withdrawals: 0 }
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
	let LogData::Tornado(data) = &log.data else {
		return Err(Error::InvalidLog.into());
	};

	match *data {
		Log::Deposit { index, commitment, .. } => {
			if index != self.state.deposits {
				return Err(Error::InvalidDepositIndex(self.state.deposits, index).into());
			}
			if commitment >= FR_MODULUS {
				return Err(Error::InvalidDepositCommitment(commitment, index).into());
			}
			self.state.deposits += 1;
		},
		Log::Withdrawal { nullifier_hash, .. } => {
			if nullifier_hash >= FR_MODULUS {
				return Err(Error::InvalidWithdrawalNullifierHash(nullifier_hash).into());
			}
			self.state.withdrawals += 1;
		},
	}

	Ok(())
}

async fn verify_part(&self, block: BlockId) -> Result<()>
{
	let balance = self.contract.provider()
		.get_balance(*self.contract.address())
		.block_id(block).await
		.map_err(Error::TransportError)?;
	let (quot, rem) = balance.div_rem(self.state.denomination);
	let diff = self.state.deposits - self.state.withdrawals;

	if quot == diff && rem.is_zero() {
		Ok(())
	} else {
		Err(Error::InvalidBalance(balance, diff).into())
	}
}

}
