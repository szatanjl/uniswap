#![expect(
	clippy::many_single_char_names, clippy::similar_names,
	clippy::struct_field_names,
	reason = "Compatibility with circom code",
)]
#![expect(
	clippy::indexing_slicing, clippy::unwrap_used,
	reason = "Never panics or bug",
)]

#[cfg(test)]
#[path = "../../utests/tornado/circuit.rs"]
mod tests;

use std::{array, iter, sync::LazyLock};

use alloy::primitives::keccak256;
use ark_bn254::Fr;
use ark_ff::{AdditiveGroup as _, BigInteger as _, Field as _, PrimeField as _};
use blake_hash::{Blake256, Digest as _};
use lib_tornado::{WTNS_LEN, WTNS_MAP};

use super::fr_ext::FrExt as _;

static PEDERSEN_BASE: LazyLock<[[Fr; 2]; 3]> = LazyLock::new(|| {
	array::from_fn(Pedersen::base)
});

static MIMC_CONSTS: LazyLock<[Fr; 220]> = LazyLock::new(|| {
	let mut hash = keccak256(b"mimcsponge");
	array::from_fn(|i| {
		let c = if i > 0 && i < 219 {
			Fr::from_hash(hash)
		} else {
			Fr::ZERO
		};
		hash = keccak256(hash);
		c
	})
});

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Withdraw {
	s_nullifier: Fr,
	s_secret: Fr,
	s_root: Fr,
	s_path_elements: [Fr; 20],
	s_path_indices: [Fr; 20],

	s_one: Fr,
	s_nullifier_hash: Fr,

	s_recipient: Fr,
	s_relayer: Fr,
	s_fee: Fr,
	s_refund: Fr,
	s_recipient_square: Fr,
	s_relayer_square: Fr,
	s_fee_square: Fr,
	s_refund_square: Fr,

	c_hasher: CommitmentHasher,
	c_tree: MerkleTreeChecker,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CommitmentHasher {
	s_nullifier: Fr,
	s_secret: Fr,
	s_nullifier_hash: Fr,
	s_commitment: Fr,

	c_nullifier_bits: NumToBits,
	c_secret_bits: NumToBits,
	c_nullifier_hasher: Pedersen,
	c_commitment_hasher: Pedersen,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct NumToBits {
	s_in: Fr,
	s_out: [Fr; 248],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pedersen {
	s_in: Vec<Fr>,
	s_out: [Fr; 2],
	c_segments: Vec<Segment>,
	c_adders: Vec<BabyAdd>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Segment {
	s_base: [Fr; 2],
	s_in: Vec<Fr>,
	s_out: [Fr; 2],

	c_e2m: EdwardsToMontgomery,
	c_m2e: MontgomeryToEdwards,
	c_windows: Vec<Window4>,
	c_doublers1: Vec<MontgomeryDouble>,
	c_doublers2: Vec<MontgomeryDouble>,
	c_adders: Vec<MontgomeryAdd>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Window4 {
	s_base: [Fr; 2],
	s_in: [Fr; 4],
	s_out: [Fr; 2],
	s_out8: [Fr; 2],

	c_dbl2: MontgomeryDouble,
	c_adr3: MontgomeryAdd,
	c_adr4: MontgomeryAdd,
	c_adr5: MontgomeryAdd,
	c_adr6: MontgomeryAdd,
	c_adr7: MontgomeryAdd,
	c_adr8: MontgomeryAdd,
	c_mux: Mux32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Mux32([Mux3; 2]);

#[derive(Debug, Clone, PartialEq, Eq)]
struct Mux3 {
	s_c: [Fr; 8],
	s_s: [Fr; 3],
	s_s10: Fr,

	s_a10: Fr,
	s_a1: Fr,
	s_a0: Fr,
	s_a: Fr,

	s_a210: Fr,
	s_a21: Fr,
	s_a20: Fr,
	s_a2: Fr,

	s_out: Fr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BabyAdd {
	s_x1: Fr,
	s_y1: Fr,
	s_x2: Fr,
	s_y2: Fr,

	s_beta: Fr,
	s_gamma: Fr,
	s_delta: Fr,
	s_tau: Fr,

	s_xout: Fr,
	s_yout: Fr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct EdwardsToMontgomery {
	s_in: [Fr; 2],
	s_out: [Fr; 2],
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct MontgomeryToEdwards {
	s_in: [Fr; 2],
	s_out: [Fr; 2],
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct MontgomeryAdd {
	s_in1: [Fr; 2],
	s_in2: [Fr; 2],
	s_lamda: Fr,
	s_out: [Fr; 2],
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct MontgomeryDouble {
	s_in: [Fr; 2],
	s_x1_2: Fr,
	s_lamda: Fr,
	s_out: [Fr; 2],
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct MerkleTreeChecker {
	s_leaf: Fr,
	s_root: Fr,
	s_path_elements: [Fr; 20],
	s_path_indices: [Fr; 20],

	c_selectors: [DualMux; 20],
	c_hashers: [HashLeftRight; 20],
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DualMux {
	s_in: [Fr; 2],
	s_s: Fr,
	s_out: [Fr; 2],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HashLeftRight {
	s_left: Fr,
	s_right: Fr,
	s_hash: Fr,
	c_hasher: MimcSponge,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct MimcSponge {
	s_ins: Vec<Fr>,
	s_k: Fr,
	s_outs: [Fr; 1],
	c_s: Vec<MimcFeistel>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct MimcFeistel {
	s_xl_in: Fr,
	s_xr_in: Fr,
	s_k: Fr,

	s_t2: [Fr; 220],
	s_t4: [Fr; 220],
	s_xl: [Fr; 219],
	s_xr: [Fr; 219],

	s_xl_out: Fr,
	s_xr_out: Fr,
}

impl Withdraw
{

#[expect(clippy::too_many_arguments, reason = "Compatibility with circom code")]
pub fn new(
	s_nullifier: Fr,
	s_secret: Fr,
	s_root: Fr,
	s_path_elements: &[Fr; 20],
	s_path_indices: &[Fr; 20],
	s_recipient: Fr,
	s_relayer: Fr,
	s_fee: Fr,
) -> Self
{
	let c_hasher = CommitmentHasher::new(s_nullifier, s_secret);
	let s_nullifier_hash = c_hasher.s_nullifier_hash;

	let c_tree = MerkleTreeChecker::new(
		c_hasher.s_commitment,
		s_root,
		s_path_elements,
		s_path_indices,
	);

	let s_recipient_square = s_recipient * s_recipient;
	let s_relayer_square = s_relayer * s_relayer;
	let s_fee_square = s_fee * s_fee;

	let s_refund = Fr::ZERO;
	let s_refund_square = Fr::ZERO;
	let s_one = Fr::ONE;

	Self {
		s_nullifier, s_secret, s_root,
		s_path_elements: *s_path_elements,
		s_path_indices: *s_path_indices,
		s_one, s_nullifier_hash,
		s_recipient, s_relayer, s_fee, s_refund,
		s_recipient_square, s_relayer_square,
		s_fee_square, s_refund_square,
		c_hasher, c_tree,
	}
}

pub const fn nullifier_hash(&self) -> Fr
{
	self.s_nullifier_hash
}

pub fn witness(&self) -> Vec<Fr>
{
	let mut witness = vec![Fr::ZERO; WTNS_LEN];

	for (val, idx) in self.iter().zip(WTNS_MAP) {
		witness[*idx] = val;
	}

	witness
}

fn iter(&self) -> impl Iterator<Item = Fr>
{
	iter::empty()
		.chain([self.s_fee, self.s_fee_square])
		.chain(self.c_hasher.iter())
		.chain([
			self.s_nullifier,
			self.s_nullifier_hash,
			self.s_one,
		])
		.chain(self.s_path_elements)
		.chain(self.s_path_indices)
		.chain([
			self.s_recipient,
			self.s_recipient_square,
			self.s_refund,
			self.s_refund_square,
			self.s_relayer,
			self.s_relayer_square,
			self.s_root,
			self.s_secret,
		])
		.chain(self.c_tree.iter())
}

}

impl CommitmentHasher
{

fn new(s_nullifier: Fr, s_secret: Fr) -> Self
{
	let c_nullifier_bits = NumToBits::new(s_nullifier);
	let c_secret_bits = NumToBits::new(s_secret);
	let c_nullifier_hasher = Pedersen::new(c_nullifier_bits.s_out.into());
	let bits = c_nullifier_bits.s_out.into_iter()
		.chain(c_secret_bits.s_out).collect();
	let c_commitment_hasher = Pedersen::new(bits);

	let s_nullifier_hash = c_nullifier_hasher.s_out[0];
	let s_commitment = c_commitment_hasher.s_out[0];

	Self {
		s_nullifier, s_secret, s_nullifier_hash, s_commitment,
		c_nullifier_bits, c_secret_bits,
		c_nullifier_hasher, c_commitment_hasher,
	}
}

fn iter(&self) -> impl Iterator<Item = Fr>
{
	iter::empty()
		.chain([self.s_commitment])
		.chain(self.c_commitment_hasher.iter())
		.chain([self.s_nullifier])
		.chain(self.c_nullifier_bits.iter())
		.chain([self.s_nullifier_hash])
		.chain(self.c_nullifier_hasher.iter())
		.chain([self.s_secret])
		.chain(self.c_secret_bits.iter())
}

}

impl NumToBits
{

pub fn new(s_in: Fr) -> Self
{
	let bits = s_in.into_bigint().to_bits_le();
	let s_out = array::from_fn(|i| {
		if bits[i] {
			Fr::ONE
		} else {
			Fr::ZERO
		}
	});

	Self { s_in, s_out }
}

fn iter(&self) -> impl Iterator<Item = Fr>
{
	iter::once(self.s_in).chain(self.s_out)
}

}

impl Pedersen
{

pub fn new(s_in: Vec<Fr>) -> Self
{
	let base = *PEDERSEN_BASE;

	let mut c_segments = Vec::new();
	let mut c_adders = Vec::new();

	for (i, segment) in s_in.chunks(200).enumerate() {
		c_segments.push(Segment::new(base[i], segment.into()));
		if i == 0 {
			// Do nothing
		} else if i == 1 {
			c_adders.push(BabyAdd::new(c_segments[0].s_out, c_segments[1].s_out));
		} else {
			let p = [c_adders[i - 2].s_xout, c_adders[i - 2].s_yout];
			c_adders.push(BabyAdd::new(p, c_segments[i].s_out));
		}
	}

	let s_out = c_adders.last().map_or_else(
		|| c_segments[0].s_out,
		|adder| [adder.s_xout, adder.s_yout],
	);

	Self { s_in, s_out, c_segments, c_adders }
}

pub fn commitment(nullifier: Fr, secret: Fr) -> Fr
{
	let bits = NumToBits::new(nullifier).s_out.into_iter()
		.chain(NumToBits::new(secret).s_out).collect();

	Self::new(bits).s_out[0]
}

fn iter(&self) -> impl Iterator<Item = Fr>
{
	iter::empty()
		.chain(self.c_adders.iter().flat_map(BabyAdd::iter))
		.chain(self.s_in.iter().copied())
		.chain(self.s_out)
		.chain(self.c_segments.iter().flat_map(Segment::iter))
}

#[expect(clippy::unreachable, reason = "Never happens or bug")]
fn base(idx: usize) -> [Fr; 2]
{
	for i in 0.. {
		let data = format!("PedersenGenerator_{:0>32}_{:0>32}", idx, i);
		let mut hash = Blake256::digest(data.as_bytes());
		if let Some(hash) = hash.as_mut_array() &&
		   let Some(base) = Self::point_from_bytes(*hash) {
			// return base * 8;
			let base = EdwardsToMontgomery::new(base).s_out;
			let base = Window4::new(base, Default::default()).s_out8;
			return MontgomeryToEdwards::new(base).s_out;
		}
	}

	unreachable!("Must eventually find a valid point");
}

fn point_from_bytes(mut bytes: [u8; 32]) -> Option<[Fr; 2]>
{
	let a = Fr::from(168_700);
	let d = Fr::from(168_696);

	let sign = (bytes[31] & 0x80) != 0;
	bytes[31] &= 0x3F;

	let y = Fr::from_le(&bytes)?;
	let d = (a - d * y.square()).inverse()?;
	let x = ((Fr::ONE - y.square()) * d).sqrt()?;

	if sign == (x < -Fr::ONE / Fr::from(2)) {
		Some([-x, y])
	} else {
		Some([x, y])
	}
}

}

impl Segment
{

fn new(s_base: [Fr; 2], s_in: Vec<Fr>) -> Self
{
	assert!(s_in.len().is_multiple_of(4), "Bug: s_in.len() must be multiple of 4");

	let c_e2m = EdwardsToMontgomery::new(s_base);

	let mut c_windows = Vec::new();
	let mut c_doublers1 = Vec::new();
	let mut c_doublers2 = Vec::new();
	let mut c_adders = Vec::new();

	for (i, bits) in s_in.chunks(4).enumerate() {
		let bits = bits.try_into().unwrap();
		if i == 0 {
			c_windows.push(Window4::new(c_e2m.s_out, bits));
		} else {
			c_doublers1.push(MontgomeryDouble::new(c_windows[i - 1].s_out8));
			c_doublers2.push(MontgomeryDouble::new(c_doublers1[i - 1].s_out));
			c_windows.push(Window4::new(c_doublers2[i - 1].s_out, bits));
			if i == 1 {
				c_adders.push(MontgomeryAdd::new(c_windows[0].s_out, c_windows[i].s_out));
			} else {
				c_adders.push(MontgomeryAdd::new(c_adders[i - 2].s_out, c_windows[i].s_out));
			}
		}
	}

	let c_m2e = MontgomeryToEdwards::new(c_adders.last().unwrap().s_out);
	let s_out = c_m2e.s_out;

	Self {
		s_base, s_in, s_out,
		c_e2m, c_m2e,
		c_windows, c_doublers1, c_doublers2, c_adders,
	}
}

fn iter(&self) -> impl Iterator<Item = Fr>
{
	iter::empty()
		.chain(self.c_adders.iter().flat_map(MontgomeryAdd::iter))
		.chain(self.s_base)
		.chain(self.c_doublers1.iter().flat_map(MontgomeryDouble::iter))
		.chain(self.c_doublers2.iter().flat_map(MontgomeryDouble::iter))
		.chain(self.c_e2m.iter())
		.chain(self.s_in.iter().copied())
		.chain(self.c_m2e.iter())
		.chain(self.s_out)
		.chain(self.c_windows.iter().flat_map(Window4::iter))
}

}

impl Window4
{

fn new(s_base: [Fr; 2], s_in: [Fr; 4]) -> Self
{
	let c_dbl2 = MontgomeryDouble::new(s_base);
	let c_adr3 = MontgomeryAdd::new(s_base, c_dbl2.s_out);
	let c_adr4 = MontgomeryAdd::new(s_base, c_adr3.s_out);
	let c_adr5 = MontgomeryAdd::new(s_base, c_adr4.s_out);
	let c_adr6 = MontgomeryAdd::new(s_base, c_adr5.s_out);
	let c_adr7 = MontgomeryAdd::new(s_base, c_adr6.s_out);
	let c_adr8 = MontgomeryAdd::new(s_base, c_adr7.s_out);

	let x = [
		s_base[0], c_dbl2.s_out[0], c_adr3.s_out[0],
		c_adr4.s_out[0], c_adr5.s_out[0], c_adr6.s_out[0],
		c_adr7.s_out[0], c_adr8.s_out[0],
	];
	let y = [
		s_base[1], c_dbl2.s_out[1], c_adr3.s_out[1],
		c_adr4.s_out[1], c_adr5.s_out[1], c_adr6.s_out[1],
		c_adr7.s_out[1], c_adr8.s_out[1],
	];
	let [a, b, c, _] = s_in;
	let s = [a, b, c];
	let c_mux = Mux32::new(x, y, s);

	let s_out = if s_in[3] == Fr::ZERO {
		[c_mux.0[0].s_out, c_mux.0[1].s_out]
	} else {
		[c_mux.0[0].s_out, -c_mux.0[1].s_out]
	};
	let s_out8 = c_adr8.s_out;

	Self {
		s_base, s_in, s_out, s_out8,
		c_dbl2, c_adr3, c_adr4, c_adr5, c_adr6, c_adr7, c_adr8,
		c_mux,
	}
}

fn iter(&self) -> impl Iterator<Item = Fr>
{
	iter::empty()
		.chain(self.c_adr3.iter())
		.chain(self.c_adr4.iter())
		.chain(self.c_adr5.iter())
		.chain(self.c_adr6.iter())
		.chain(self.c_adr7.iter())
		.chain(self.c_adr8.iter())
		.chain(self.s_base)
		.chain(self.c_dbl2.iter())
		.chain(self.s_in)
		.chain(self.c_mux.iter())
		.chain(self.s_out)
		.chain(self.s_out8)
}

}

impl Mux32
{

fn new(x: [Fr; 8], y: [Fr; 8], s: [Fr; 3]) -> Self
{
	Self([Mux3::new(x, s), Mux3::new(y, s)])
}

fn iter(&self) -> impl Iterator<Item = Fr>
{
	iter::empty()
		.chain([
			self.0[0].s_a,
			self.0[1].s_a,
			self.0[0].s_a0,
			self.0[1].s_a0,
			self.0[0].s_a1,
			self.0[1].s_a1,
			self.0[0].s_a10,
			self.0[1].s_a10,
			self.0[0].s_a2,
			self.0[1].s_a2,
			self.0[0].s_a20,
			self.0[1].s_a20,
			self.0[0].s_a21,
			self.0[1].s_a21,
			self.0[0].s_a210,
			self.0[1].s_a210,
		])
		.chain(self.0[0].s_c)
		.chain(self.0[1].s_c)
		.chain([
			self.0[0].s_out,
			self.0[1].s_out,
		])
		.chain(self.0[0].s_s)
		.chain([self.0[0].s_s10])
}

}

impl Mux3
{

fn new(c: [Fr; 8], s: [Fr; 3]) -> Self
{
	let s_s10 = s[0] * s[1];

	let s_a10  = (c[3] - c[2] - c[1] + c[0]) * s_s10;
	let s_a1   = (c[2] - c[0]) * s[1];
	let s_a0   = (c[1] - c[0]) * s[0];
	let s_a    =  c[0];

	let s_a210 = (c[7] - c[6] - c[5] + c[4]) * s_s10 - s_a10;
	let s_a21  = (c[6] - c[4]) * s[1] - s_a1;
	let s_a20  = (c[5] - c[4]) * s[0] - s_a0;
	let s_a2   =  c[4] - s_a;

	let s_out = (s_a210 + s_a21 + s_a20 + s_a2) * s[2] +
	            ( s_a10 +  s_a1 +  s_a0 +  s_a);

	Self {
		s_c: c, s_s: s, s_s10,
		s_a10, s_a1, s_a0, s_a,
		s_a210, s_a21, s_a20, s_a2,
		s_out,
	}
}

}

impl BabyAdd
{

fn new(in1: [Fr; 2], in2: [Fr; 2]) -> Self
{
	let a = Fr::from(168_700);
	let d = Fr::from(168_696);

	let s_beta = in1[0] * in2[1];
	let s_gamma = in1[1] * in2[0];
	let s_delta = (-a * in1[0] + in1[1]) * (in2[0] + in2[1]);
	let s_tau = s_beta * s_gamma;

	let s_xout = (s_beta + s_gamma) / (Fr::ONE + d * s_tau);
	let s_yout = (s_delta + a * s_beta - s_gamma) / (Fr::ONE - d * s_tau);

	Self {
		s_x1: in1[0], s_y1: in1[1], s_x2: in2[0], s_y2: in2[1],
		s_beta, s_gamma, s_delta, s_tau,
		s_xout, s_yout,
	}
}

fn iter(&self) -> impl Iterator<Item = Fr>
{
	[
		self.s_beta,
		self.s_delta,
		self.s_gamma,
		self.s_tau,
		self.s_x1,
		self.s_x2,
		self.s_xout,
		self.s_y1,
		self.s_y2,
		self.s_yout,
	].into_iter()
}

}

impl EdwardsToMontgomery
{

fn new(s_in: [Fr; 2]) -> Self
{
	let x = (Fr::ONE + s_in[1]) / (Fr::ONE - s_in[1]);
	let y = x / s_in[0];

	Self { s_in, s_out: [x, y] }
}

fn iter(&self) -> impl Iterator<Item = Fr>
{
	self.s_in.into_iter().chain(self.s_out)
}

}

impl MontgomeryToEdwards
{

fn new(s_in: [Fr; 2]) -> Self
{
	let x = s_in[0] / s_in[1];
	let y = (s_in[0] - Fr::ONE) / (s_in[0] + Fr::ONE);

	Self { s_in, s_out: [x, y] }
}

fn iter(&self) -> impl Iterator<Item = Fr>
{
	self.s_in.into_iter().chain(self.s_out)
}

}

impl MontgomeryAdd
{

fn new(s_in1: [Fr; 2], s_in2: [Fr; 2]) -> Self
{
	let a = Fr::from(168_700);
	let d = Fr::from(168_696);
	let b = Fr::from(4) / (a - d);
	let a = Fr::from(2) * (a + d) / (a - d);

	let s_lamda = (s_in2[1] - s_in1[1]) / (s_in2[0] - s_in1[0]);
	let x = b * s_lamda.square() - a - s_in1[0] - s_in2[0];
	let y = s_lamda * (s_in1[0] - x) - s_in1[1];

	Self { s_in1, s_in2, s_lamda, s_out: [x, y] }
}

fn iter(&self) -> impl Iterator<Item = Fr>
{
	iter::empty()
		.chain(self.s_in1)
		.chain(self.s_in2)
		.chain([self.s_lamda])
		.chain(self.s_out)
}

}

impl MontgomeryDouble
{

fn new(s_in: [Fr; 2]) -> Self
{
	let a = Fr::from(168_700);
	let d = Fr::from(168_696);
	let b = Fr::from(4) / (a - d);
	let a = (a + d).double() / (a - d);

	let s_x1_2 = s_in[0].square();
	let s_lamda = (Fr::from(3) * s_x1_2 + a.double() * s_in[0] + Fr::ONE) / (b.double() * s_in[1]);
	let x = b * s_lamda.square() - a - s_in[0].double();
	let y = s_lamda * (s_in[0] - x) - s_in[1];

	Self { s_in, s_x1_2, s_lamda, s_out: [x, y] }
}

fn iter(&self) -> impl Iterator<Item = Fr>
{
	iter::empty()
		.chain(self.s_in)
		.chain([self.s_lamda])
		.chain(self.s_out)
		.chain([self.s_x1_2])
}

}

impl MerkleTreeChecker
{

fn new(
	s_leaf: Fr,
	s_root: Fr,
	s_path_elements: &[Fr; 20],
	s_path_indices: &[Fr; 20],
) -> Self
{
	let mut c_selectors = Vec::new();
	let mut c_hashers: Vec<HashLeftRight> = Vec::new();

	for i in 0..20 {
		if i == 0 {
			c_selectors.push(DualMux::new([s_leaf, s_path_elements[i]], s_path_indices[i]));
		} else {
			c_selectors.push(DualMux::new([c_hashers[i - 1].s_hash, s_path_elements[i]], s_path_indices[i]));
		}
		c_hashers.push(HashLeftRight::new(c_selectors[i].s_out[0], c_selectors[i].s_out[1]));
	}

	Self {
		s_leaf, s_root,
		s_path_elements: *s_path_elements,
		s_path_indices: *s_path_indices,
		c_selectors: c_selectors.try_into().unwrap(),
		c_hashers: c_hashers.try_into().unwrap(),
	}
}

fn iter(&self) -> impl Iterator<Item = Fr>
{
	iter::empty()
		.chain(self.c_hashers.iter().flat_map(HashLeftRight::iter))
		.chain([self.s_leaf])
		.chain(self.s_path_elements)
		.chain(self.s_path_indices)
		.chain([self.s_root])
		.chain(self.c_selectors.iter().flat_map(DualMux::iter))
}

}

impl DualMux
{

fn new(s_in: [Fr; 2], s_s: Fr) -> Self
{
	let s_out = if s_s == Fr::ZERO {
		[s_in[0], s_in[1]]
	} else {
		[s_in[1], s_in[0]]
	};

	Self { s_in, s_s, s_out }
}

fn iter(&self) -> impl Iterator<Item = Fr>
{
	iter::empty()
		.chain(self.s_in)
		.chain(self.s_out)
		.chain([self.s_s])
}

}

impl HashLeftRight
{

pub fn new(s_left: Fr, s_right: Fr) -> Self
{
	let c_hasher = MimcSponge::new(vec![s_left, s_right], Fr::ZERO);
	let s_hash = c_hasher.s_outs[0];

	Self { s_left, s_right, s_hash, c_hasher }
}

pub fn hash(left: Fr, right: Fr) -> Fr
{
	Self::new(left, right).s_hash
}

fn iter(&self) -> impl Iterator<Item = Fr>
{
	let iter = iter::empty()
		.chain([self.s_hash])
		.chain(self.c_hasher.iter())
		.chain([self.s_left, self.s_right]);

	Box::new(iter)
}

}

impl MimcSponge
{

fn new(s_ins: Vec<Fr>, s_k: Fr) -> Self
{
	let mut c_s = Vec::new();

	for (i, &ins) in s_ins.iter().enumerate() {
		if i == 0 {
			c_s.push(MimcFeistel::new(ins, Fr::ZERO, s_k));
		} else {
			c_s.push(MimcFeistel::new(c_s[i - 1].s_xl_out + ins, c_s[i - 1].s_xr_out, s_k));
		}
	}

	let s_outs = [c_s.last().unwrap().s_xl_out];

	Self { s_ins, s_k, s_outs, c_s }
}

fn iter(&self) -> impl Iterator<Item = Fr>
{
	iter::empty()
		.chain(self.c_s.iter().flat_map(MimcFeistel::iter))
		.chain(self.s_ins.iter().copied())
		.chain([self.s_k])
		.chain(self.s_outs)
}

}

impl MimcFeistel
{

fn new(s_xl_in: Fr, s_xr_in: Fr, s_k: Fr) -> Self
{
	let c = *MIMC_CONSTS;

	let mut s_t2 = Vec::new();
	let mut s_t4 = Vec::new();
	let mut s_xl = Vec::new();
	let mut s_xr = Vec::new();
	let mut s_xl_out = Fr::ZERO;
	let mut s_xr_out = Fr::ZERO;

	for i in 0..220 {
		let t = if i == 0 {
			s_k + s_xl_in
		} else {
			s_k + s_xl[i - 1] + c[i]
		};
		s_t2.push(t.square());
		s_t4.push(s_t2[i].square());
		if i == 0 {
			s_xl.push(s_xr_in + s_t4[i] * t);
			s_xr.push(s_xl_in);
		} else if i < 219 {
			s_xl.push(s_xr[i - 1] + s_t4[i] * t);
			s_xr.push(s_xl[i - 1]);
		} else {
			s_xr_out = s_xr[i - 1] + s_t4[i] * t;
			s_xl_out = s_xl[i - 1];
		}
	}

	Self {
		s_xl_in, s_xr_in, s_k,
		s_t2: s_t2.try_into().unwrap(),
		s_t4: s_t4.try_into().unwrap(),
		s_xl: s_xl.try_into().unwrap(),
		s_xr: s_xr.try_into().unwrap(),
		s_xl_out, s_xr_out,
	}
}

fn iter(&self) -> impl Iterator<Item = Fr>
{
	iter::empty()
		.chain([self.s_k])
		.chain(self.s_t2)
		.chain(self.s_t4)
		.chain(self.s_xl)
		.chain([self.s_xl_in, self.s_xl_out])
		.chain(self.s_xr)
		.chain([self.s_xr_in, self.s_xr_out])
}

}
