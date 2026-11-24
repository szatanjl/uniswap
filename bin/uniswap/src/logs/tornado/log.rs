use std::{fmt::{Display, Formatter, Result as FmtResult}, str::FromStr};

use alloy::{
	primitives::{Address, B256, TxHash, U256},
	providers::Provider as _,
	rpc::types::Log as RawLog,
	sol_types::SolEvent as _,
};

use crate::provider::Provider;
use super::{sol::ITornado, super::log::{Error, Result}};

pub const EVENTS: &[B256] = &[
	ITornado::Deposit::SIGNATURE_HASH,
	ITornado::Withdrawal::SIGNATURE_HASH,
];

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Log {
	Deposit { index: u32, commitment: B256, from: Address, to: Address },
	Withdrawal { nullifier_hash: B256, to: Address, relayer: Address, fee: U256 },
}

impl Display for Log
{

fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult
{
	match *self {
		Self::Deposit { index, commitment, from, to } => {
			write!(f, "Deposit {} {} {} {}", index, commitment, from, to)
		},
		Self::Withdrawal { nullifier_hash, to, relayer, fee } => {
			write!(f, "Withdrawal {} {} {} {}", nullifier_hash, to, relayer, fee)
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

	if typ == "Deposit" {
		let index = s.next().ok_or(())?.parse().map_err(|_| ())?;
		let commitment = s.next().ok_or(())?.parse().map_err(|_| ())?;
		let from = s.next().ok_or(())?.parse().map_err(|_| ())?;
		let to = s.next().ok_or(())?.parse().map_err(|_| ())?;

		if s.next().is_some() {
			return Err(());
		}

		Ok(Self::Deposit { index, commitment, from, to })
	} else if typ == "Withdrawal" {
		let nullifier_hash = s.next().ok_or(())?.parse().map_err(|_| ())?;
		let to = s.next().ok_or(())?.parse().map_err(|_| ())?;
		let relayer = s.next().ok_or(())?.parse().map_err(|_| ())?;
		let fee = s.next().ok_or(())?.parse().map_err(|_| ())?;

		if s.next().is_some() {
			return Err(());
		}

		Ok(Self::Withdrawal { nullifier_hash, to, relayer, fee })
	} else {
		Err(())
	}
}

}

impl Log
{

pub async fn decode(
	topic: B256,
	log: &RawLog,
	tx_hash: TxHash,
	provider: &Provider,
) -> Result<Option<Self>>
{
	match topic {
		ITornado::Deposit::SIGNATURE_HASH => {
			let data: ITornado::Deposit =
				log.log_decode_validate()?.inner.data;
			provider.get_transaction_receipt(tx_hash).await?.map_or(
				Err(Error::DecodeTornadoDeposit(tx_hash, data.leafIndex)),
				|tx| Ok(Some(Self::Deposit {
					index: data.leafIndex,
					commitment: data.commitment,
					from: tx.from,
					to: tx.to.unwrap_or(Address::ZERO),
				})),
			)
		},
		ITornado::Withdrawal::SIGNATURE_HASH => {
			let data: ITornado::Withdrawal =
				log.log_decode_validate()?.inner.data;
			Ok(Some(Self::Withdrawal {
				nullifier_hash: data.nullifierHash,
				to: data.to,
				relayer: data.relayer,
				fee: data.fee,
			}))
		},
		_ => Ok(None),
	}
}

}
