#![expect(dead_code, reason = "TODO")]

use std::fmt::{Display, Formatter, Result as FmtResult};

use alloy::{primitives::{B256, I256, U160, U256}, sol_types::SolEvent as _};

use super::sol::LiquidityProvider;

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
