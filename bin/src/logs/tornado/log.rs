use std::{fmt::{Display, Formatter, Result as FmtResult}, str::FromStr};

use alloy::{primitives::{Address, B256}, sol_types::SolEvent as _};

use super::sol::ITornado;

pub const EVENTS: &[B256] = &[
	ITornado::Deposit::SIGNATURE_HASH,
	ITornado::Withdrawal::SIGNATURE_HASH,
];

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Log {
	Deposit { index: u32, commitment: B256, from: Address, to: Address },
	Withdrawal { nullifier_hash: B256, to: Address, relayer: Address },
}

impl Display for Log
{

fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult
{
	match *self {
		Self::Deposit { index, commitment, from, to } => {
			write!(f, "Deposit {} {} {} {}", index, commitment, from, to)
		},
		Self::Withdrawal { nullifier_hash, to, relayer } => {
			write!(f, "Withdrawal {} {} {}", nullifier_hash, to, relayer)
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

		if s.next().is_some() {
			return Err(());
		}

		Ok(Self::Withdrawal { nullifier_hash, to, relayer })
	} else {
		Err(())
	}
}

}
