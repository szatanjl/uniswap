use std::fmt::{Display, Formatter, Result as FmtResult};

use alloy::{
	primitives::{Address, B256, I256, U160, U256},
	rpc::types::Log as RawLog,
	sol_types::SolEvent as _,
};

use super::{sol::LP3::{self, Ratelimit}, super::log::Result};

pub const EVENTS: &[B256] = &[
	LP3::LP_ConfigOperator::SIGNATURE_HASH,
	LP3::LP_ConfigSwap::SIGNATURE_HASH,
	LP3::LP_ConfigMint::SIGNATURE_HASH,
	LP3::LP_ConfigRatelimit::SIGNATURE_HASH,

	LP3::LP_Kill::SIGNATURE_HASH,
	LP3::LP_Withdraw::SIGNATURE_HASH,
	LP3::LP_Withdraw0::SIGNATURE_HASH,
	LP3::LP_Withdraw1::SIGNATURE_HASH,

	LP3::LP_Reallocate::SIGNATURE_HASH,
	LP3::LP_Collect::SIGNATURE_HASH,
	LP3::LP_Burn::SIGNATURE_HASH,
	LP3::LP_Swap::SIGNATURE_HASH,
	LP3::LP_RecalculateTicks::SIGNATURE_HASH,
	LP3::LP_Mint::SIGNATURE_HASH,
];

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Log {
	pub id: Option<U256>,
	pub data: LogData,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LogData {
	ConfigOperator { operator: Address },
	ConfigSwap { pool: Address, range: u64 },
	ConfigMint { range: u64, threshold: u64 },
	ConfigRatelimit { ratelimit: Vec<Ratelimit> },

	Kill { liquidity: U256, zero_for_one: bool, price_limit: U160 },
	Withdraw { token: Address, amount: U256 },
	Withdraw0 {
		requested: U256, withdrawn: U256,
		burn: bool, swap: bool, limit: bool,
	},
	Withdraw1 {
		requested: U256, withdrawn: U256,
		burn: bool, swap: bool, limit: bool,
	},

	Reallocate { norm_before: U256, norm_after: U256 },
	Collect { norm_before: U256, norm_after: U256 },
	Burn {
		liquidity: u128,
		burned0: U256, burned1: U256,
		collected0: u128, collected1: u128,
	},
	Swap { amount0: I256, amount1: I256, limit: bool },
	RecalculateTicks {
		price: U160,
		old_threshold_lower: U160, old_threshold_upper: U160,
		new_threshold_lower: U160, new_threshold_upper: U160,
		old_range_lower: U160, old_range_upper: U160,
		new_range_lower: U160, new_range_upper: U160,
	},
	Mint { amount0: U256, amount1: U256, liquidity: u128 },
}

impl Display for Log
{

fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult
{
	write!(f, "{}", self.data)
}

}

impl Display for LogData
{

#[expect(clippy::pattern_type_mismatch, reason = "To avoid using `ref`")]
#[expect(clippy::use_debug, reason = "Exception")]
fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult
{
	match self {
		Self::ConfigOperator { operator } => {
			write!(f, "Config operator={}", operator)
		},
		Self::ConfigSwap { pool, range } => {
			write!(f, "Config swap pool={} range={}", pool, range)
		},
		Self::ConfigMint { range, threshold } => {
			write!(f, "Config mint range={} threshold={}",
				range, threshold)
		},
		Self::ConfigRatelimit { ratelimit } => {
			write!(f, "Config ratelimit={:?}", ratelimit)
		},

		Self::Kill { liquidity, zero_for_one, price_limit } => {
			write!(f, "Kill liquidity={} zeroForOne={} priceLimit={}",
				liquidity, zero_for_one, price_limit)
		},
		Self::Withdraw { token, amount } => {
			write!(f, "Withdraw token={} amount={}", token, amount)
		},
		Self::Withdraw0 { requested, withdrawn, burn, swap, limit } => {
			write!(f, "Withdraw0 requested={} withdrawn={} (burn={} swap={} limit={})",
				requested, withdrawn, burn, swap, limit)
		},
		Self::Withdraw1 { requested, withdrawn, burn, swap, limit } => {
			write!(f, "Withdraw1 requested={} withdrawn={} (burn={} swap={} limit={})",
				requested, withdrawn, burn, swap, limit)
		},

		Self::Reallocate { norm_before, norm_after } => {
			if norm_after > norm_before {
				let diff = norm_after - norm_before;
				let perc = norm_after * U256::from(10000) / norm_before;
				write!(f, "Reallocate before={} after={} diff=+{} perc=+{}",
					norm_before, norm_after, diff, perc)
			} else {
				let diff = norm_before - norm_after;
				let perc = norm_before * U256::from(10000) / norm_after;
				write!(f, "Reallocate before={} after={} diff=-{} perc=-{}",
					norm_before, norm_after, diff, perc)
			}
		},
		Self::Collect { norm_before, norm_after } => {
			if norm_after > norm_before {
				let diff = norm_after - norm_before;
				let perc = norm_after * U256::from(10000) / norm_before;
				write!(f, "Collect before={} after={} diff=+{} perc=+{}",
					norm_before, norm_after, diff, perc)
			} else {
				let diff = norm_before - norm_after;
				let perc = norm_before * U256::from(10000) / norm_after;
				write!(f, "Collect before={} after={} diff=-{} perc=-{}",
					norm_before, norm_after, diff, perc)
			}
		},
		Self::Burn { liquidity, burned0, burned1, collected0, collected1 } => {
			write!(f, "Burn liquidity={} -> burned=({} {}) collected=({} {})",
				liquidity, burned0, burned1, collected0, collected1)
		},
		Self::Swap { amount0, amount1, limit } => {
			write!(f, "Swap {} <-> {} (limit={})",
				amount0, amount1, limit)
		},
		Self::RecalculateTicks {
			price,
			old_threshold_lower, old_threshold_upper,
			new_threshold_lower, new_threshold_upper,
			old_range_lower, old_range_upper,
			new_range_lower, new_range_upper,
		} => {
			write!(f, "RecalculateTicks price={} threshold=({}-{} -> {}-{}) range=({}-{} -> {}-{})",
				price,
				old_threshold_lower, old_threshold_upper,
				new_threshold_lower, new_threshold_upper,
				old_range_lower, old_range_upper,
				new_range_lower, new_range_upper,
			)
		},
		Self::Mint { amount0, amount1, liquidity } => {
			write!(f, "Mint amount=({} {}) -> liquidity={}",
				amount0, amount1, liquidity)
		},
	}
}

}

impl Log
{

#[expect(clippy::too_many_lines, reason = "Long match")]
pub fn decode(topic: B256, log: &RawLog) -> Result<Option<Self>>
{
	match topic {
		LP3::LP_ConfigOperator::SIGNATURE_HASH => {
			let data: LP3::LP_ConfigOperator =
				log.log_decode_validate()?.inner.data;
			let log = LogData::ConfigOperator {
				operator: data.operator,
			};
			Ok(Some(Self { id: Some(data.id), data: log }))
		},
		LP3::LP_ConfigSwap::SIGNATURE_HASH => {
			let data: LP3::LP_ConfigSwap =
				log.log_decode_validate()?.inner.data;
			let log = LogData::ConfigSwap {
				pool: data.pool,
				range: data.range,
			};
			Ok(Some(Self { id: Some(data.id), data: log }))
		},
		LP3::LP_ConfigMint::SIGNATURE_HASH => {
			let data: LP3::LP_ConfigMint =
				log.log_decode_validate()?.inner.data;
			let log = LogData::ConfigMint {
				range: data.range,
				threshold: data.threshold,
			};
			Ok(Some(Self { id: Some(data.id), data: log }))
		},
		LP3::LP_ConfigRatelimit::SIGNATURE_HASH => {
			let data: LP3::LP_ConfigRatelimit =
				log.log_decode_validate()?.inner.data;
			let log = LogData::ConfigRatelimit {
				ratelimit: data.ratelimit,
			};
			Ok(Some(Self { id: Some(data.id), data: log }))
		},

		LP3::LP_Kill::SIGNATURE_HASH => {
			let data: LP3::LP_Kill =
				log.log_decode_validate()?.inner.data;
			let log = LogData::Kill {
				liquidity: data.liquidity,
				zero_for_one: data.zeroForOne,
				price_limit: data.priceLimit,
			};
			Ok(Some(Self { id: Some(data.id), data: log }))
		},
		LP3::LP_Withdraw::SIGNATURE_HASH => {
			let data: LP3::LP_Withdraw =
				log.log_decode_validate()?.inner.data;
			let log = LogData::Withdraw {
				token: data.token,
				amount: data.amount,
			};
			Ok(Some(Self { id: Some(data.id), data: log }))
		},
		LP3::LP_Withdraw0::SIGNATURE_HASH => {
			let data: LP3::LP_Withdraw0 =
				log.log_decode_validate()?.inner.data;
			let log = LogData::Withdraw0 {
				requested: data.requested,
				withdrawn: data.withdrawn,
				burn: data.burn,
				swap: data.swap,
				limit: data.limit,
			};
			Ok(Some(Self { id: Some(data.id), data: log }))
		},
		LP3::LP_Withdraw1::SIGNATURE_HASH => {
			let data: LP3::LP_Withdraw1 =
				log.log_decode_validate()?.inner.data;
			let log = LogData::Withdraw1 {
				requested: data.requested,
				withdrawn: data.withdrawn,
				burn: data.burn,
				swap: data.swap,
				limit: data.limit,
			};
			Ok(Some(Self { id: Some(data.id), data: log }))
		},

		LP3::LP_Reallocate::SIGNATURE_HASH => {
			let data: LP3::LP_Reallocate =
				log.log_decode_validate()?.inner.data;
			let log = LogData::Reallocate {
				norm_before: data.normBefore,
				norm_after: data.normAfter,
			};
			Ok(Some(Self { id: Some(data.id), data: log }))
		},
		LP3::LP_Collect::SIGNATURE_HASH => {
			let data: LP3::LP_Collect =
				log.log_decode_validate()?.inner.data;
			let log = LogData::Collect {
				norm_before: data.normBefore,
				norm_after: data.normAfter,
			};
			Ok(Some(Self { id: Some(data.id), data: log }))
		},
		LP3::LP_Burn::SIGNATURE_HASH => {
			let data: LP3::LP_Burn =
				log.log_decode_validate()?.inner.data;
			let log = LogData::Burn {
				liquidity: data.liquidity,
				burned0: data.burned0,
				burned1: data.burned1,
				collected0: data.collected0,
				collected1: data.collected1,
			};
			Ok(Some(Self { id: Some(data.id), data: log }))
		},
		LP3::LP_Swap::SIGNATURE_HASH => {
			let data: LP3::LP_Swap =
				log.log_decode_validate()?.inner.data;
			let log = LogData::Swap {
				amount0: data.amount0,
				amount1: data.amount1,
				limit: data.limit,
			};
			Ok(Some(Self { id: Some(data.id), data: log }))
		},
		LP3::LP_RecalculateTicks::SIGNATURE_HASH => {
			let data: LP3::LP_RecalculateTicks =
				log.log_decode_validate()?.inner.data;
			let log = LogData::RecalculateTicks {
				price: data.price,
				old_threshold_lower: data.oldThresholdLower,
				old_threshold_upper: data.oldThresholdUpper,
				new_threshold_lower: data.newThresholdLower,
				new_threshold_upper: data.newThresholdUpper,
				old_range_lower: data.oldRangeLower,
				old_range_upper: data.oldRangeUpper,
				new_range_lower: data.newRangeLower,
				new_range_upper: data.newRangeUpper,
			};
			Ok(Some(Self { id: Some(data.id), data: log }))
		},
		LP3::LP_Mint::SIGNATURE_HASH => {
			let data: LP3::LP_Mint =
				log.log_decode_validate()?.inner.data;
			let log = LogData::Mint {
				amount0: data.amount0,
				amount1: data.amount1,
				liquidity: data.liquidity,
			};
			Ok(Some(Self { id: Some(data.id), data: log }))
		},
		_ => Ok(None),
	}
}

}
