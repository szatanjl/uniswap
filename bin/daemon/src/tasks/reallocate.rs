use std::result::Result as StdResult;

use alloy::{
	sol,
	contract::Error as ContractError,
	network::{AnyNetwork, AnyTransactionReceipt},
	primitives::{TxHash, U256},
	sol_types::{Error as LogDecodeError, SolEvent},
};
use async_trait::async_trait;
use thiserror::Error;
use tokio::time::Duration;

use crate::{
	db::{Chain, Date, DateFile},
	log::{error, info},
	provider::Provider,
};
use super::Task;
use self::LP3::LP3Instance;

#[derive(Debug, Error)]
enum Error {
	#[error("Contract error: {0}")]
	Contract(#[from] ContractError),
	#[error("Log decode error: {0}: {1}")]
	LogDecode(TxHash, LogDecodeError),
	#[error("Event not found: {0}: {1}")]
	NotFound(TxHash, &'static str),
	#[error("Swap hit limit: {0}")]
	SwapLimit(TxHash),
}

type Result<T = (), E = Error> = StdResult<T, E>;

pub struct Reallocate {
	pub chain: Chain,
}

#[async_trait]
impl Task for Reallocate
{

const INTERVAL: Duration = Duration::from_mins(1);

#[expect(clippy::pattern_type_mismatch, reason = "To avoid using `ref`")]
async fn run(&mut self)
{
	for (addr, date) in &mut self.chain.lp3 {
		let lp3 = LP3Instance::new(*addr, &self.chain.rpc);
		match reallocate(lp3, date).await {
			Ok(None) => {},
			Ok(Some((true, norm_before, norm_after))) => {
				info!("{}:{} reallocate: {} -> {}",
					self.chain.name, addr, norm_before, norm_after);
			},
			Ok(Some((false, norm_before, norm_after))) => {
				info!("{}:{} collect: {} -> {}",
					self.chain.name, addr, norm_before, norm_after);
			},
			Err(e) => {
				error!("{}:{} reallocate error: {}",
					self.chain.name, addr, e);
			},
		}
	}
}

}

async fn reallocate(
	lp3: LP3Instance<&Provider, AnyNetwork>,
	date: &mut DateFile,
) -> Result<Option<(bool, U256, U256)>>
{
	let should_reallocate = lp3.shouldReallocate().call().await?;

	let tx = if should_reallocate.res {
		lp3.reallocate(should_reallocate.price).send_sync().await?
	} else if Date::now().add(Duration::from_hours(24)) > date.get() {
		lp3.collect().send_sync().await?
	} else {
		return Ok(None);
	};

	date.set();

	if !should_reallocate.res {
		let log: LP3::LP_Collect = decode(&tx)?;
		return Ok(Some((false, log.normBefore, log.normAfter)));
	}

	let log: LP3::LP_Swap = decode(&tx)?;
	if log.limit {
		return Err(Error::SwapLimit(tx.tx_hash()));
	}

	let log: LP3::LP_Reallocate = decode(&tx)?;
	Ok(Some((true, log.normBefore, log.normAfter)))
}

fn decode<T: SolEvent>(tx: &AnyTransactionReceipt) -> Result<T>
{
	let log = tx.logs().iter()
		.find(|log| log.topic0() == Some(&T::SIGNATURE_HASH))
		.ok_or(Error::NotFound(tx.tx_hash(), T::SIGNATURE))?;
	let log = log.log_decode_validate()
		.map_err(|e| Error::LogDecode(tx.tx_hash(), e))?;

	Ok(log.inner.data)
}

sol!
{

#[sol(rpc)]
contract LP3
{
	event LP_Reallocate(uint256 id, uint256 normBefore, uint256 normAfter);
	event LP_Collect(uint256 id, uint256 normBefore, uint256 normAfter);
	event LP_Swap(uint256 id, int256 amount0, int256 amount1, bool limit);

	function shouldReallocate() public view returns (bool res, uint160 price);
	function reallocate(uint160 price) public;
	function collect() public;
}

}
