use alloy::{
	contract::Error as ContractError,
	network::AnyNetwork,
	primitives::{Address, BlockHash, BlockNumber, U256},
	providers::{Provider as _, transport::TransportError},
};
use async_trait::async_trait;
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

#[derive(Debug, Error)]
pub enum Error {
	#[error("Transport error: {0}")]
	TransportError(#[from] TransportError),
	#[error("Contract error: {0}")]
	ContractError(#[from] ContractError),
	#[error("Invalid Tornado log")]
	InvalidLog,
	#[error("Invalid index on deposit, expected {0}, got {1}")]
	InvalidDepositIndex(u32, u32),
	#[error("Wrong balance (deposits - withdrawals), expected {0}, got {1}")]
	InvalidBalance(U256, u32),
}

#[derive(Debug)]
pub struct Verificator<'a> {
	contract: ITornadoInstance<&'a Provider, AnyNetwork>,
	denomination: U256,
	deposits: u32,
	withdrawals: u32,
}

#[async_trait]
impl<'a> Verify<'a> for Verificator<'a>
{

async fn new(addr: Address, provider: &'a Provider) -> Result<Self>
{
	let contract = ITornadoInstance::new(addr, provider);
	let denomination = contract.denomination().call().await
		.map_err(Error::ContractError)?;

	Ok(Self { contract, denomination, deposits: 0, withdrawals: 0 })
}

#[expect(clippy::pattern_type_mismatch, reason = "To avoid using `ref`")]
async fn verify_log(&mut self, log: &RawLog) -> Result<()>
{
	let LogData::Tornado(data) = &log.data else {
		return Err(Error::InvalidLog.into());
	};

	if let Log::Deposit { index, .. } = *data {
		if index != self.deposits {
			return Err(Error::InvalidDepositIndex(self.deposits, index).into());
		}
		self.deposits += 1;
	} else {
		self.withdrawals += 1;
	}

	Ok(())
}

async fn verify_part(
	&self,
	block_hash: BlockHash,
	block_number: BlockNumber,
) -> Result<()>
{
	let mut res = self.contract.provider()
		.get_balance(*self.contract.address())
		.block_id(block_hash.into()).await;
	if res.is_err() {
		res = self.contract.provider()
			.get_balance(*self.contract.address())
			.block_id(block_number.into()).await;
	}

	let balance = res.map_err(Error::TransportError)?;
	let (quot, rem) = balance.div_rem(self.denomination);
	let diff = self.deposits - self.withdrawals;

	if quot == diff && rem.is_zero() {
		Ok(())
	} else {
		Err(Error::InvalidBalance(balance, diff).into())
	}
}

}
