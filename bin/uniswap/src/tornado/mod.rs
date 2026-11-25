#![expect(clippy::definition_in_module_root, reason = "TODO")]

mod circuit;
mod fr_ext;
mod merkle_tree;
mod proof;

use std::result::Result as StdResult;

use alloy::primitives::{Address, B256, FixedBytes, U256};
use ark_bn254::{Fq, Fr};
use ark_ff::PrimeField as _;
use lib_tornado::KEY;
use thiserror::Error;

use self::{
	circuit::{Pedersen, Withdraw},
	fr_ext::FrExt as _,
	proof::Proof as GrothProof,
	merkle_tree::MerkleTree,
};

#[derive(Debug, Error)]
pub enum Error {
	#[error("Invalid commitment: {0}")]
	InvalidCommitment(B256),
	#[error("Invalid nullifier: {0}")]
	InvalidNullifier(B248),
	#[error("Invalid secret: {0}")]
	InvalidSecret(B248),
	#[error("Invalid recipient: {0}")]
	InvalidRecipient(Address),
	#[error("Invalid relayer: {0}")]
	InvalidRelayer(Address),
	#[error("Invalid fee: {0}")]
	InvalidFee(U256),
	#[error("Commitment not found: {0}")]
	CommitmentNotFound(Fr),
	#[error("Bug: Invalid path")]
	InvalidPath,
}

pub type Result<T, E = Error> = StdResult<T, E>;

#[expect(clippy::struct_field_names, reason = "False positive")]
pub struct Proof {
	pub root: B256,
	pub nullifier_hash: B256,
	pub proof: Vec<u8>,
}

pub type B248 = FixedBytes<31>;

pub fn commitment(nullifier: B248, secret: B248) -> Result<B256>
{
	let Some(nullifier) = Fr::from_le(nullifier.as_slice()) else {
		return Err(Error::InvalidNullifier(nullifier));
	};
	let Some(secret) = Fr::from_le(secret.as_slice()) else {
		return Err(Error::InvalidSecret(secret));
	};

	let commitment = Pedersen::commitment(nullifier, secret).to_be();

	Ok(B256::new(commitment))
}

#[expect(clippy::too_many_arguments, reason = "Exception")]
pub fn proof(
	commitments: Vec<B256>,
	nullifier: B248,
	secret: B248,
	recipient: Address,
	relayer_fee: Option<(Address, U256)>,
) -> Result<Proof>
{
	let leaves = commitments.into_iter().map(|commitment| {
		Fr::from_be(commitment.as_slice())
			.ok_or(Error::InvalidCommitment(commitment))
	}).collect::<Result<Vec<_>>>()?;
	let Some(nullifier) = Fr::from_le(nullifier.as_slice()) else {
		return Err(Error::InvalidNullifier(nullifier));
	};
	let Some(secret) = Fr::from_le(secret.as_slice()) else {
		return Err(Error::InvalidSecret(secret));
	};
	let Some(recipient) = Fr::from_be(recipient.as_slice()) else {
		return Err(Error::InvalidRecipient(recipient));
	};
	let (relayer, fee) = relayer_fee.unwrap_or_default();
	let Some(relayer) = Fr::from_be(relayer.as_slice()) else {
		return Err(Error::InvalidRelayer(relayer));
	};
	let Some(fee) = Fr::from_le(fee.as_le_slice()) else {
		return Err(Error::InvalidFee(fee));
	};

	let commitment = Pedersen::commitment(nullifier, secret);
	let merkle_tree = MerkleTree::new(leaves);
	let Some(path) = merkle_tree.path(&commitment, 20) else {
		return Err(Error::CommitmentNotFound(commitment));
	};
	let Ok(elements) = path.elements.try_into() else {
		return Err(Error::InvalidPath);
	};
	let Ok(indices) = path.indices.try_into() else {
		return Err(Error::InvalidPath);
	};

	let circuit = Withdraw::new(
		nullifier,
		secret,
		path.root,
		&elements,
		&indices,
		recipient,
		relayer,
		fee,
	);
	let nullifier_hash = circuit.nullifier_hash();
	let witness = circuit.witness();

	let proof = GrothProof::new(&KEY, &witness, Fr::random(), Fr::random());
	let proof: Vec<u8> = [
		proof.a.x, proof.a.y, proof.b.x.c1, proof.b.x.c0,
		proof.b.y.c1, proof.b.y.c0, proof.c.x, proof.c.y,
	].into_iter().flat_map(fq_to_be).collect();

	Ok(Proof {
		root: B256::new(path.root.to_be()),
		nullifier_hash: B256::new(nullifier_hash.to_be()),
		proof,
	})
}

fn fq_to_be(x: Fq) -> [u8; 32]
{
	let mut bytes = [0; 32];

	let limbs = x.into_bigint().0;
	bytes[  .. 8].copy_from_slice(&limbs[3].to_be_bytes());
	bytes[ 8..16].copy_from_slice(&limbs[2].to_be_bytes());
	bytes[16..24].copy_from_slice(&limbs[1].to_be_bytes());
	bytes[24..  ].copy_from_slice(&limbs[0].to_be_bytes());

	bytes
}
