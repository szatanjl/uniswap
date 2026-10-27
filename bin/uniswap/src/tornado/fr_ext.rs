use alloy::primitives::B256;
use rand::random;

use ark_bn254::Fr;
use ark_ff::{BigInt, PrimeField as _};

pub trait FrExt: Sized {
	fn from_le(bytes: &[u8]) -> Option<Self>;
	fn from_be(bytes: &[u8]) -> Option<Self>;
	fn from_hash(hash: B256) -> Self;
	fn random() -> Self;
	fn to_le(&self) -> [u8; 32];
	fn to_be(&self) -> [u8; 32];
}

impl FrExt for Fr
{

fn from_le(bytes: &[u8]) -> Option<Self>
{
	let mut arr = [0; 32];
	arr.get_mut(..bytes.len())?.copy_from_slice(bytes);

	let limbs = [
		u64::from_le_bytes(arr[  .. 8].try_into().ok()?),
		u64::from_le_bytes(arr[ 8..16].try_into().ok()?),
		u64::from_le_bytes(arr[16..24].try_into().ok()?),
		u64::from_le_bytes(arr[24..  ].try_into().ok()?),
	];

	Self::from_bigint(BigInt::new(limbs))
}

fn from_be(bytes: &[u8]) -> Option<Self>
{
	let mut arr = [0; 32];
	let arr_mut = arr.get_mut(..bytes.len())?;
	arr_mut.copy_from_slice(bytes);
	arr_mut.reverse();

	Self::from_le(&arr)
}

#[expect(
	clippy::indexing_slicing, clippy::unwrap_used,
	reason = "Never panics or bug",
)]
fn from_hash(mut hash: B256) -> Self
{
	let low = hash[31];
	hash[..31].reverse();
	hash[31] = 0;
	let high = Self::from_le(hash.as_slice()).unwrap();

	high * Self::from(256) + Self::from(low)
}

fn random() -> Self
{
	Self::new(BigInt::new(random()))
}

fn to_le(&self) -> [u8; 32]
{
	let mut bytes = [0; 32];

	let limbs = self.into_bigint().0;
	bytes[  .. 8].copy_from_slice(&limbs[0].to_le_bytes());
	bytes[ 8..16].copy_from_slice(&limbs[1].to_le_bytes());
	bytes[16..24].copy_from_slice(&limbs[2].to_le_bytes());
	bytes[24..  ].copy_from_slice(&limbs[3].to_le_bytes());

	bytes
}

fn to_be(&self) -> [u8; 32]
{
	let mut bytes = self.to_le();
	bytes.reverse();

	bytes
}

}
