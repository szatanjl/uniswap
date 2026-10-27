#![expect(unexpected_cfgs, reason = "Bug in ark_ff::MontConfig")]

mod generated;

use ark_bn254::{G1Affine, G2Affine};
use ark_ff::{Fp256, MontBackend, MontConfig};

pub use self::generated::{KEY, WTNS_LEN, WTNS_MAP};

pub type Fr = Fp256<MontBackend<FrConfig, 4>>;

#[derive(Debug, Clone, Copy, MontConfig)]
#[modulus = "21888242871839275222246405745257275088548364400416034343698204186575808495617"]
#[generator = "7"]
pub struct FrConfig;

#[derive(Debug, Clone)]
pub struct Key {
	pub a: &'static [G1Affine],
	pub b1: &'static [G1Affine],
	pub b2: &'static [G2Affine],
	pub c: &'static [G1Affine],
	pub h: &'static [G1Affine],

	pub pols_a: &'static [&'static [(usize, Fr)]],
	pub pols_b: &'static [&'static [(usize, Fr)]],

	pub alpha: G1Affine,
	pub beta1: G1Affine,
	pub beta2: G2Affine,
	pub delta1: G1Affine,
	pub delta2: G2Affine,
}
