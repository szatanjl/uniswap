use std::result::Result as StdResult;

use alloy::{
	sol,
	contract::Error as ContractError,
	network::AnyNetwork,
	primitives::{I256, TxHash},
	sol_types::{Error as LogDecodeError, SolEvent as _},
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
	#[error("Reallocate event not found: {0}")]
	ReallocateNotFound(TxHash),
	#[error("Collect event not found: {0}")]
	CollectNotFound(TxHash),
	#[error("Swap event not found: {0}")]
	SwapNotFound(TxHash),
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
			Ok(Some((true, norm_diff))) => {
				info!("{}:{} reallocate: {}", self.chain.name, addr, norm_diff);
			},
			Ok(Some((false, norm_diff))) => {
				info!("{}:{} collect: {}", self.chain.name, addr, norm_diff);
			},
			Err(e) => {
				error!("{}:{} reallocate error: {}", self.chain.name, addr, e);
			},
		}
	}
}

}

async fn reallocate(
	lp3: LP3Instance<&Provider, AnyNetwork>,
	date: &mut DateFile,
) -> Result<Option<(bool, I256)>>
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
	let tx_hash = tx.tx_hash();

	let swap = tx.logs().iter().find(|log| {
		log.topic0().copied() == Some(LP3::LP_Swap::SIGNATURE_HASH)
	}).ok_or(Error::SwapNotFound(tx_hash))?;
	let swap: LP3::LP_Swap = swap.log_decode_validate()
		.map_err(|e| Error::LogDecode(tx_hash, e))?.inner.data;
	if swap.limit {
		return Err(Error::SwapLimit(tx_hash));
	}

	let norm_diff = if should_reallocate.res {
		let log = tx.logs().iter().find(|log| {
			log.topic0().copied() == Some(LP3::LP_Reallocate::SIGNATURE_HASH)
		}).ok_or(Error::ReallocateNotFound(tx_hash))?;
		log.log_decode_validate::<LP3::LP_Reallocate>()
			.map_err(|e| Error::LogDecode(tx_hash, e))?.inner.data.normDiff
	} else {
		let log = tx.logs().iter().find(|log| {
			log.topic0().copied() == Some(LP3::LP_Collect::SIGNATURE_HASH)
		}).ok_or(Error::CollectNotFound(tx_hash))?;
		log.log_decode_validate::<LP3::LP_Collect>()
			.map_err(|e| Error::LogDecode(tx_hash, e))?.inner.data.normDiff
	};

	Ok(Some((should_reallocate.res, norm_diff)))
}

sol!
{

#[sol(rpc)]
contract LP3
{
	event LP_Reallocate(uint256 id, int256 normDiff);
	event LP_Collect(uint256 id, int256 normDiff);
	event LP_Swap(uint256 id, int256 amount0, int256 amount1, bool limit);

	function shouldReallocate() public view returns (bool res, uint160 price);
	function reallocate(uint160 price) public;
	function collect() public;
}

}
