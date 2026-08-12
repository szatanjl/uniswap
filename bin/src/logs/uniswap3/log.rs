use std::{fmt::{Display, Formatter, Result as FmtResult}, str::FromStr};

use alloy::{
	primitives::aliases::{B256, I24, I256, U160},
	sol_types::SolEvent as _,
};

use super::sol::IUniswapV3Pool;

pub const EVENTS: &[B256] = &[
	IUniswapV3Pool::Initialize::SIGNATURE_HASH,
	IUniswapV3Pool::Mint::SIGNATURE_HASH,
	IUniswapV3Pool::Burn::SIGNATURE_HASH,
	IUniswapV3Pool::Swap::SIGNATURE_HASH,
];

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Log {
	Initialize { price: U160 },
	Mint { tick_lower: I24, tick_upper: I24, liquidity: u128 },
	Burn { tick_lower: I24, tick_upper: I24, liquidity: u128 },
	Swap { amount0: I256, amount1: I256, limit: U160, exact_output: bool },
}

impl Display for Log
{

fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult
{
	match *self {
		Self::Initialize { price } => {
			write!(f, "Init {}", price)
		},
		Self::Mint { tick_lower, tick_upper, liquidity } => {
			write!(f, "Mint {} {} {}", tick_lower, tick_upper, liquidity)
		},
		Self::Burn { tick_lower, tick_upper, liquidity } => {
			write!(f, "Burn {} {} {}", tick_lower, tick_upper, liquidity)
		},
		Self::Swap { amount0, amount1, limit, exact_output } => {
			let exact_output = if exact_output { "O" } else { "I" };
			write!(f, "Swap {} {} {} {}", exact_output, amount0, amount1, limit)
		},
	}
}

}

impl FromStr for Log
{

type Err = ();

#[expect(clippy::map_err_ignore, reason = "Ignore parsing errors")]
fn from_str(s: &str) -> Result<Self, Self::Err>
{
	let mut s = s.split(' ');
	let typ = s.next().ok_or(())?;

	if typ == "Init" {
		let price = s.next().ok_or(())?.parse().map_err(|_| ())?;

		if s.next().is_some() {
			return Err(());
		}

		Ok(Self::Initialize { price })
	} else if typ == "Mint" {
		let tick_lower = s.next().ok_or(())?.parse().map_err(|_| ())?;
		let tick_upper = s.next().ok_or(())?.parse().map_err(|_| ())?;
		let liquidity = s.next().ok_or(())?.parse().map_err(|_| ())?;

		if s.next().is_some() {
			return Err(());
		}

		Ok(Self::Mint { tick_lower, tick_upper, liquidity })
	} else if typ == "Burn" {
		let tick_lower = s.next().ok_or(())?.parse().map_err(|_| ())?;
		let tick_upper = s.next().ok_or(())?.parse().map_err(|_| ())?;
		let liquidity = s.next().ok_or(())?.parse().map_err(|_| ())?;

		if s.next().is_some() {
			return Err(());
		}

		Ok(Self::Burn { tick_lower, tick_upper, liquidity })
	} else if typ == "Swap" {
		let exact_output = match s.next() {
			Some("I") => false,
			Some("O") => true,
			_ => return Err(()),
		};
		let amount0 = s.next().ok_or(())?.parse().map_err(|_| ())?;
		let amount1 = s.next().ok_or(())?.parse().map_err(|_| ())?;
		let limit = s.next().ok_or(())?.parse().map_err(|_| ())?;

		if s.next().is_some() {
			return Err(());
		}

		Ok(Self::Swap { amount0, amount1, limit, exact_output })
	} else {
		Err(())
	}
}

}
