use std::fmt::{Display, Formatter, Result as FmtResult};

use alloy::{
	primitives::{Address, B256, I256, U160, U256},
	rpc::types::Log as RawLog,
	sol_types::SolEvent as _,
};

use super::{sol::LP3::{self, Ratelimit}, super::log::Result};

pub const EVENTS: &[B256] = &[
	LP3::LP_ConfigureOperator::SIGNATURE_HASH,
	LP3::LP_ConfigureSwap::SIGNATURE_HASH,
	LP3::LP_ConfigureMint::SIGNATURE_HASH,
	LP3::LP_ConfigureRatelimit::SIGNATURE_HASH,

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
	ConfigureOperator { operator: Address },
	ConfigureSwap { pool: Address, range: u64 },
	ConfigureMint { range: u64, threshold: u64 },
	ConfigureRatelimit { ratelimit: Vec<Ratelimit> },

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

	Reallocate,
	Collect,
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
		Self::ConfigureOperator { operator } => {
			write!(f, "Configure operator={}", operator)
		},
		Self::ConfigureSwap { pool, range } => {
			write!(f, "Configure swap pool={} range={}", pool, range)
		},
		Self::ConfigureMint { range, threshold } => {
			write!(f, "Configure mint range={} threshold={}",
				range, threshold)
		},
		Self::ConfigureRatelimit { ratelimit } => {
			write!(f, "Configure ratelimit={:?}", ratelimit)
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

		Self::Reallocate => {
			write!(f, "Reallocate")
		},
		Self::Collect => {
			write!(f, "Collect")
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
		LP3::LP_ConfigureOperator::SIGNATURE_HASH => {
			let data: LP3::LP_ConfigureOperator =
				log.log_decode_validate()?.inner.data;
			let log = LogData::ConfigureOperator {
				operator: data.operator,
			};
			Ok(Some(Self { id: Some(data.id), data: log }))
		},
		LP3::LP_ConfigureSwap::SIGNATURE_HASH => {
			let data: LP3::LP_ConfigureSwap =
				log.log_decode_validate()?.inner.data;
			let log = LogData::ConfigureSwap {
				pool: data.pool,
				range: data.range,
			};
			Ok(Some(Self { id: Some(data.id), data: log }))
		},
		LP3::LP_ConfigureMint::SIGNATURE_HASH => {
			let data: LP3::LP_ConfigureMint =
				log.log_decode_validate()?.inner.data;
			let log = LogData::ConfigureMint {
				range: data.range,
				threshold: data.threshold,
			};
			Ok(Some(Self { id: Some(data.id), data: log }))
		},
		LP3::LP_ConfigureRatelimit::SIGNATURE_HASH => {
			let data: LP3::LP_ConfigureRatelimit =
				log.log_decode_validate()?.inner.data;
			let log = LogData::ConfigureRatelimit {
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
			Ok(Some(Self { id: Some(data.id), data: LogData::Reallocate }))
		},
		LP3::LP_Collect::SIGNATURE_HASH => {
			let data: LP3::LP_Collect =
				log.log_decode_validate()?.inner.data;
			Ok(Some(Self { id: Some(data.id), data: LogData::Collect }))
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
