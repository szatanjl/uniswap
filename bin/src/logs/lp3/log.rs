use std::fmt::{Display, Formatter, Result as FmtResult};

use alloy::{
	primitives::{B256, I256, U160, U256},
	rpc::types::Log as RawLog,
	sol_types::SolEvent as _,
};

use super::{sol::LiquidityProvider, super::log::Result};

pub const EVENTS: &[B256] = &[
	LiquidityProvider::LP_Kill::SIGNATURE_HASH,
	LiquidityProvider::LP_Kill0::SIGNATURE_HASH,
	LiquidityProvider::LP_Kill1::SIGNATURE_HASH,

	LiquidityProvider::LP_WithdrawAll0::SIGNATURE_HASH,
	LiquidityProvider::LP_WithdrawAll1::SIGNATURE_HASH,
	LiquidityProvider::LP_Withdraw0::SIGNATURE_HASH,
	LiquidityProvider::LP_Withdraw1::SIGNATURE_HASH,

	LiquidityProvider::LP_Configure::SIGNATURE_HASH,
	LiquidityProvider::LP_Reallocate::SIGNATURE_HASH,
	LiquidityProvider::LP_Collect::SIGNATURE_HASH,

	LiquidityProvider::LP_Burn::SIGNATURE_HASH,
	LiquidityProvider::LP_Swap::SIGNATURE_HASH,
	LiquidityProvider::LP_RecalculateTicks::SIGNATURE_HASH,
	LiquidityProvider::LP_Mint::SIGNATURE_HASH,
];

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Log {
	Kill,
	Kill0 { swap: bool },
	Kill1 { swap: bool },

	WithdrawAll0 { amount: U256, transfer: bool },
	WithdrawAll1 { amount: U256, transfer: bool },
	Withdraw0 {
		requested: U256, withdrawn: U256,
		burn: bool, swap: bool, transfer: bool,
	},
	Withdraw1 {
		requested: U256, withdrawn: U256,
		burn: bool, swap: bool, transfer: bool,
	},

	Configure { swap_range: u64, mint_range: u64, mint_threshold: u64 },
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
	match *self {
		Self::Kill => {
			write!(f, "Kill")
		},
		Self::Kill0 { swap } => {
			write!(f, "Kill0 swap={}", swap)
		},
		Self::Kill1 { swap } => {
			write!(f, "Kill1 swap={}", swap)
		},

		Self::WithdrawAll0 { amount, transfer } => {
			write!(f, "WithdrawAll0 amount={} transfer={}",
				amount, transfer)
		},
		Self::WithdrawAll1 { amount, transfer } => {
			write!(f, "WithdrawAll1 amount={} transfer={}",
				amount, transfer)
		},
		Self::Withdraw0 { requested, withdrawn, burn, swap, transfer } => {
			write!(f, "Withdraw0 requested={} withdrawn={} (burn={} swap={} transfer={})",
				requested, withdrawn, burn, swap, transfer)
		},
		Self::Withdraw1 { requested, withdrawn, burn, swap, transfer } => {
			write!(f, "Withdraw1 requested={} withdrawn={} (burn={} swap={} transfer={})",
				requested, withdrawn, burn, swap, transfer)
		},

		Self::Configure { swap_range, mint_range, mint_threshold } => {
			write!(f, "Configure swap_range={} mint_range={} mint_threshold={}",
				swap_range, mint_range, mint_threshold)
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
		LiquidityProvider::LP_Kill::SIGNATURE_HASH => {
			log.log_decode_validate::<LiquidityProvider::LP_Kill>()?;
			Ok(Some(Self::Kill))
		},
		LiquidityProvider::LP_Kill0::SIGNATURE_HASH => {
			let data: LiquidityProvider::LP_Kill0 =
				log.log_decode_validate()?.inner.data;
			Ok(Some(Self::Kill0 { swap: data.swap }))
		},
		LiquidityProvider::LP_Kill1::SIGNATURE_HASH => {
			let data: LiquidityProvider::LP_Kill1 =
				log.log_decode_validate()?.inner.data;
			Ok(Some(Self::Kill1 { swap: data.swap }))
		},

		LiquidityProvider::LP_WithdrawAll0::SIGNATURE_HASH => {
			let data: LiquidityProvider::LP_WithdrawAll0 =
				log.log_decode_validate()?.inner.data;
			Ok(Some(Self::WithdrawAll0 {
				amount: data.amount,
				transfer: data.transfer,
			}))
		},
		LiquidityProvider::LP_WithdrawAll1::SIGNATURE_HASH => {
			let data: LiquidityProvider::LP_WithdrawAll1 =
				log.log_decode_validate()?.inner.data;
			Ok(Some(Self::WithdrawAll1 {
				amount: data.amount,
				transfer: data.transfer,
			}))
		},
		LiquidityProvider::LP_Withdraw0::SIGNATURE_HASH => {
			let data: LiquidityProvider::LP_Withdraw0 =
				log.log_decode_validate()?.inner.data;
			Ok(Some(Self::Withdraw0 {
				requested: data.requested,
				withdrawn: data.withdrawn,
				burn: data.burn,
				swap: data.swap,
				transfer: data.transfer,
			}))
		},
		LiquidityProvider::LP_Withdraw1::SIGNATURE_HASH => {
			let data: LiquidityProvider::LP_Withdraw1 =
				log.log_decode_validate()?.inner.data;
			Ok(Some(Self::Withdraw1 {
				requested: data.requested,
				withdrawn: data.withdrawn,
				burn: data.burn,
				swap: data.swap,
				transfer: data.transfer,
			}))
		},

		LiquidityProvider::LP_Configure::SIGNATURE_HASH => {
			let data: LiquidityProvider::LP_Configure =
				log.log_decode_validate()?.inner.data;
			Ok(Some(Self::Configure {
				swap_range: data.swapRange,
				mint_range: data.mintRange,
				mint_threshold: data.mintThreshold,
			}))
		},
		LiquidityProvider::LP_Reallocate::SIGNATURE_HASH => {
			log.log_decode_validate::<LiquidityProvider::LP_Reallocate>()?;
			Ok(Some(Self::Reallocate))
		},
		LiquidityProvider::LP_Collect::SIGNATURE_HASH => {
			log.log_decode_validate::<LiquidityProvider::LP_Collect>()?;
			Ok(Some(Self::Collect))
		},

		LiquidityProvider::LP_Burn::SIGNATURE_HASH => {
			let data: LiquidityProvider::LP_Burn =
				log.log_decode_validate()?.inner.data;
			Ok(Some(Self::Burn {
				liquidity: data.liquidity,
				burned0: data.burned0,
				burned1: data.burned1,
				collected0: data.collected0,
				collected1: data.collected1,
			}))
		},
		LiquidityProvider::LP_Swap::SIGNATURE_HASH => {
			let data: LiquidityProvider::LP_Swap =
				log.log_decode_validate()?.inner.data;
			Ok(Some(Self::Swap {
				amount0: data.amount0,
				amount1: data.amount1,
				limit: data.limit,
			}))
		},
		LiquidityProvider::LP_RecalculateTicks::SIGNATURE_HASH => {
			let data: LiquidityProvider::LP_RecalculateTicks =
				log.log_decode_validate()?.inner.data;
			Ok(Some(Self::RecalculateTicks {
				price: data.price,
				old_threshold_lower: data.oldThresholdLower,
				old_threshold_upper: data.oldThresholdUpper,
				new_threshold_lower: data.newThresholdLower,
				new_threshold_upper: data.newThresholdUpper,
				old_range_lower: data.oldRangeLower,
				old_range_upper: data.oldRangeUpper,
				new_range_lower: data.newRangeLower,
				new_range_upper: data.newRangeUpper,
			}))
		},
		LiquidityProvider::LP_Mint::SIGNATURE_HASH => {
			let data: LiquidityProvider::LP_Mint =
				log.log_decode_validate()?.inner.data;
			Ok(Some(Self::Mint {
				amount0: data.amount0,
				amount1: data.amount1,
				liquidity: data.liquidity,
			}))
		},
		_ => Ok(None),
	}
}

}
