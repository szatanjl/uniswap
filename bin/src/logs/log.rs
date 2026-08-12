#![expect(dead_code, reason = "TODO")]

#[cfg(test)]
#[path = "../../utests/logs/log.rs"]
mod tests;

use std::{fmt::{Display, Formatter, Result as FmtResult}, str::FromStr};

use alloy::primitives::{Address, B256, BlockHash, BlockNumber, TxHash};
use chrono::NaiveDateTime;

use super::{
	lp3::{Log as Lp3, EVENTS as LP3_EVENTS},
	tornado::{Log as Tornado, EVENTS as TORNADO_EVENTS},
	uniswap3::{Log as Uniswap3, EVENTS as UNISWAP3_EVENTS},
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Log {
	pub addr: Address,
	pub datetime: NaiveDateTime,
	pub block_number: BlockNumber,
	pub block_hash: BlockHash,
	pub tx_hash: TxHash,
	pub data: LogData,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LogData {
	Tornado(Tornado),
	Uniswap3(Uniswap3),
	Lp3(Lp3),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LogType {
	Tornado,
	Uniswap3,
	Lp3,
}

impl Display for Log
{

#[expect(clippy::pattern_type_mismatch, reason = "To avoid using `ref`")]
fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult
{
	write!(f, "{} ", self.datetime.format("%Y-%m-%dT%H:%M:%S"))?;

	match &self.data {
		LogData::Tornado(log) => write!(f, "{}", log)?,
		LogData::Uniswap3(log) => write!(f, "{}", log)?,
		LogData::Lp3(log) => write!(f, "{}", log)?,
	}

	write!(f, " # {} {} {}", self.block_number, self.block_hash, self.tx_hash)
}

}

impl Log
{

pub fn new(addr: Address, typ: LogType, s: &str) -> Option<Self>
{
	let mut s = s.rsplit('\n');
	if !s.next()?.is_empty() {
		return None;
	}
	let (s1, s2) = s.next()?.rsplit_once(" # ")?;
	if s.next().is_some() {
		return None;
	}

	let mut s2 = s2.split(' ');
	let block_number = s2.next()?.parse().ok()?;
	let block_hash = s2.next()?.parse().ok()?;
	let tx_hash = s2.next()?.parse().ok()?;
	if s2.next().is_some() {
		return None;
	}

	let (datetime, data) = s1.split_once(' ')?;
	let datetime = NaiveDateTime::from_str(datetime).ok()?;

	let data = match typ {
		LogType::Tornado => LogData::Tornado(data.parse().ok()?),
		LogType::Uniswap3 => LogData::Uniswap3(data.parse().ok()?),
		LogType::Lp3 => unimplemented!("Cannot parse log type: lp3"),
	};

	Some(Self {
		addr,
		datetime,
		block_number,
		block_hash,
		tx_hash,
		data,
	})
}

}

impl Display for LogType
{

fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult
{
	write!(f, "{}", self.as_str())
}

}

impl FromStr for LogType
{

type Err = ();

fn from_str(s: &str) -> Result<Self, Self::Err>
{
	match s {
		"tornado" => Ok(Self::Tornado),
		"uniswap3" => Ok(Self::Uniswap3),
		"lp3" => Ok(Self::Lp3),
		_ => Err(()),
	}
}

}

impl LogType
{

pub const fn as_str(self) -> &'static str
{
	match self {
		Self::Tornado => "tornado",
		Self::Uniswap3 => "uniswap3",
		Self::Lp3 => "lp3",
	}
}

pub const fn events(&self) -> &[B256]
{
	match *self {
		Self::Tornado => TORNADO_EVENTS,
		Self::Uniswap3 => UNISWAP3_EVENTS,
		Self::Lp3 => LP3_EVENTS,
	}
}

}
