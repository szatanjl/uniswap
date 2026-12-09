#[cfg(test)]
#[path = "../../utests/logs/log.rs"]
mod tests;

use std::{
	fmt::{Display, Formatter, Result as FmtResult},
	result::Result as StdResult,
	str::FromStr,
};

use alloy::{
	primitives::{Address, B256, BlockHash, BlockNumber, TxHash, U256},
	providers::transport::TransportError,
	rpc::types::Log as RawLog,
	sol_types::Error as DecodeError,
};
use chrono::{DateTime, NaiveDateTime};
use futures::{StreamExt as _, TryStreamExt as _, stream};
use thiserror::Error;

use crate::provider::Provider;
use super::{
	lp3::{EVENTS as LP3_EVENTS, Log as Lp3, LogData as Lp3Data},
	tornado::{EVENTS as TORNADO_EVENTS, Log as Tornado},
	uniswap3::{EVENTS as UNISWAP3_EVENTS, Log as Uniswap3},
};

const DECODE_BATCH_SIZE: usize = 50;

#[derive(Debug, Error)]
pub enum Error {
	#[error("Decode error: {0}")]
	DecodeError(#[from] DecodeError),
	#[error("Transport error: {0}")]
	TransportError(#[from] TransportError),
	#[error("Invalid event: {0:?}")]
	InvalidEvent(Box<RawLog>),
	#[error("Unknown event: {0}, tx: {1}")]
	UnknownEvent(B256, TxHash),
	#[error("Could not decode Tornado Deposit event. tx: {0}, index: {1}")]
	DecodeTornadoDeposit(TxHash, u32),
}

pub type Result<T, E = Error> = StdResult<T, E>;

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
		// FIXME: Do proper parsing, verificator only checks id so works fine
		LogType::Lp3 => LogData::Lp3(Lp3 { id: None, data: Lp3Data::Reallocate {
			norm_before: U256::ZERO, norm_after: U256::ZERO,
		}}),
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

pub async fn decode(log: RawLog, provider: &Provider) -> Result<Self>
{
	let (
		Some(topic), Some(tx_hash),
		Some(block_number), Some(block_timestamp), Some(block_hash),
	) = (
		log.topic0().copied(), log.transaction_hash,
		log.block_number, log.block_timestamp, log.block_hash,
	) else {
		return Err(Error::InvalidEvent(Box::new(log)));
	};

	let datetime = {
		if let Ok(timestamp) = block_timestamp.try_into() &&
		   let Some(datetime) = DateTime::from_timestamp(timestamp, 0) {
			datetime.naive_utc()
		} else {
			return Err(Error::InvalidEvent(Box::new(log)));
		}
	};

	let data = {
		if let Some(data) = Tornado::decode(topic, &log, tx_hash, provider).await? {
			LogData::Tornado(data)
		} else if let Some(data) = Uniswap3::decode(topic, &log)? {
			LogData::Uniswap3(data)
		} else if let Some(data) = Lp3::decode(topic, &log)? {
			LogData::Lp3(data)
		} else {
			return Err(Error::UnknownEvent(topic, tx_hash));
		}
	};

	Ok(Self {
		addr: log.address(),
		datetime,
		block_number,
		block_hash,
		tx_hash,
		data,
	})
}

pub async fn decode_vec(
	logs: Vec<RawLog>,
	provider: &Provider,
) -> Result<Vec<Self>>
{
	let iter = logs.into_iter().map(|log| Self::decode(log, provider));

	stream::iter(iter).buffered(DECODE_BATCH_SIZE).try_collect().await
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
