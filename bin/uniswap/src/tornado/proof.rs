#[cfg(test)]
#[path = "../../utests/tornado/proof.rs"]
mod tests;

use ark_bn254::{Fr, G1Affine, G1Projective, G2Affine, G2Projective};
use ark_ff::AdditiveGroup as _;
use ark_ec::{CurveGroup as _, VariableBaseMSM as _};
use ark_poly::{EvaluationDomain as _, Radix2EvaluationDomain};
use lib_tornado::{Fr as Fr7, Key};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Proof {
	pub a: G1Affine,
	pub b: G2Affine,
	pub c: G1Affine,
}

impl Proof
{

#[expect(clippy::many_single_char_names, reason = "False positive")]
pub fn new(key: &Key, wtns: &[Fr], r: Fr, s: Fr) -> Self
{
	let a = G1Projective::msm_unchecked(key.a, wtns) +
		key.alpha + key.delta1 * r;
	let b1 = G1Projective::msm_unchecked(key.b1, wtns) +
		key.beta1 + key.delta1 * s;
	let b2 = G2Projective::msm_unchecked(key.b2, wtns) +
		key.beta2 + key.delta2 * s;

	let h = calc_h(key, wtns);
	let h = G1Projective::msm_unchecked(key.h, &h);

	let c = G1Projective::msm_unchecked(key.c, wtns) +
		h + a * s + b1 * r - key.delta1 * r * s;

	Self {
		a: a.into_affine(),
		b: b2.into_affine(),
		c: c.into_affine(),
	}
}

}

#[expect(
	clippy::indexing_slicing, clippy::unwrap_used,
	reason = "Never panics or bug",
)]
fn calc_h(key: &Key, wtns: &[Fr]) -> Vec<Fr>
{
	let domain_size = key.h.len().next_power_of_two();
	let domain = Radix2EvaluationDomain::<Fr7>::new(domain_size).unwrap();
	let domain2 = Radix2EvaluationDomain::<Fr7>::new(domain_size * 2).unwrap();
	let coset = domain.get_coset(domain2.group_gen()).unwrap();

	let mut a = vec![Fr7::ZERO; domain_size];
	let mut b = vec![Fr7::ZERO; domain_size];
	let mut ab = vec![Fr7::ZERO; 2 * domain_size];

	for ((w, &pols_a), &pols_b) in wtns.iter().zip(key.pols_a).zip(key.pols_b) {
		let w = Fr7::new_unchecked(w.0);
		for &(i, x) in pols_a {
			a[i] += w * x;
		}
		for &(i, x) in pols_b {
			b[i] += w * x;
		}
	}

	for ((ab, a), b) in ab.iter_mut().step_by(2).zip(&a).zip(&b) {
		*ab = a * b;
	}

	domain.ifft_in_place(&mut a);
	domain.ifft_in_place(&mut b);
	coset.fft_in_place(&mut a);
	coset.fft_in_place(&mut b);

	for ((ab, a), b) in ab.iter_mut().skip(1).step_by(2).zip(&a).zip(&b) {
		*ab = a * b;
	}

	domain2.ifft_in_place(&mut ab);

	ab.split_off(domain_size).into_iter()
		.map(|x| Fr::new_unchecked(x.0)).collect()
}
