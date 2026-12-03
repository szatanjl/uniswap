use std::{fmt::{Display, Formatter, Result as FmtResult}, str::FromStr};

use alloy::{
	primitives::aliases::{B256, I24, I256, U160, U256},
	rpc::types::Log as RawLog,
	sol_types::SolEvent as _,
};

use super::{sol::IUniswapV3Pool, super::log::Result};

pub const EVENTS: &[B256] = &[
	IUniswapV3Pool::Initialize::SIGNATURE_HASH,
	IUniswapV3Pool::Mint::SIGNATURE_HASH,
	IUniswapV3Pool::Burn::SIGNATURE_HASH,
	IUniswapV3Pool::Swap::SIGNATURE_HASH,
	IUniswapV3Pool::Flash::SIGNATURE_HASH,
];

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Log {
	Initialize { price: U160 },
	Mint { tick_lower: I24, tick_upper: I24, liquidity: u128 },
	Burn { tick_lower: I24, tick_upper: I24, liquidity: u128 },
	Swap { amount0: I256, amount1: I256, limit: U160, input: Option<I256> },
	Flash { amount0: U256, amount1: U256, paid0: U256, paid1: U256 },
}

impl Log
{

pub fn decode(topic: B256, log: &RawLog) -> Result<Option<Self>>
{
	match topic {
		IUniswapV3Pool::Initialize::SIGNATURE_HASH => {
			let data: IUniswapV3Pool::Initialize =
				log.log_decode_validate()?.inner.data;
			Ok(Some(Self::Initialize { price: data.sqrtPriceX96 }))
		},
		IUniswapV3Pool::Mint::SIGNATURE_HASH => {
			let data: IUniswapV3Pool::Mint =
				log.log_decode_validate()?.inner.data;
			Ok(Some(Self::Mint {
				tick_lower: data.tickLower,
				tick_upper: data.tickUpper,
				liquidity: data.amount,
			}))
		},
		IUniswapV3Pool::Burn::SIGNATURE_HASH => {
			let data: IUniswapV3Pool::Burn =
				log.log_decode_validate()?.inner.data;
			Ok(Some(Self::Burn {
				tick_lower: data.tickLower,
				tick_upper: data.tickUpper,
				liquidity: data.amount,
			}))
		},
		IUniswapV3Pool::Swap::SIGNATURE_HASH => {
			let data: IUniswapV3Pool::Swap =
				log.log_decode_validate()?.inner.data;
			Ok(Some(Self::Swap {
				amount0: data.amount0,
				amount1: data.amount1,
				limit: data.sqrtPriceX96,
				input: None,
			}))
		},
		IUniswapV3Pool::Flash::SIGNATURE_HASH => {
			let data: IUniswapV3Pool::Flash =
				log.log_decode_validate()?.inner.data;
			Ok(Some(Self::Flash {
				amount0: data.amount0,
				amount1: data.amount1,
				paid0: data.paid0,
				paid1: data.paid1,
			}))
		},
		_ => Ok(None),
	}
}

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
		Self::Swap { amount0, amount1, limit, input } => {
			if let Some(input) = input {
				write!(f, "Swap {} {} {} {}", amount0, amount1, limit, input)
			} else {
				write!(f, "Swap {} {} {}", amount0, amount1, limit)
			}
		},
		Self::Flash { amount0, amount1, paid0, paid1 } => {
			write!(f, "Flash {} {} {} {}", amount0, amount1, paid0, paid1)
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
		let amount0 = s.next().ok_or(())?.parse().map_err(|_| ())?;
		let amount1 = s.next().ok_or(())?.parse().map_err(|_| ())?;
		let limit = s.next().ok_or(())?.parse().map_err(|_| ())?;
		let input = s.next().map(str::parse).transpose().map_err(|_| ())?;

		if s.next().is_some() {
			return Err(());
		}

		Ok(Self::Swap { amount0, amount1, limit, input })
	} else if typ == "Flash" {
		let amount0 = s.next().ok_or(())?.parse().map_err(|_| ())?;
		let amount1 = s.next().ok_or(())?.parse().map_err(|_| ())?;
		let paid0 = s.next().ok_or(())?.parse().map_err(|_| ())?;
		let paid1 = s.next().ok_or(())?.parse().map_err(|_| ())?;

		if s.next().is_some() {
			return Err(());
		}

		Ok(Self::Flash { amount0, amount1, paid0, paid1 })
	} else {
		Err(())
	}
}

}
