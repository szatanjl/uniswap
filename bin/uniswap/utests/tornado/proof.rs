use std::fs::{read, read_dir};

use ark_bn254::{Fq, Fq2, Fr, G1Affine, G2Affine};
use ark_ff::{BigInt, PrimeField as _};
use lib_tornado::KEY;

use super::{Proof, super::fr_ext::FrExt as _};

fn fq_from_le(bytes: &[u8]) -> Option<Fq>
{
	let mut arr = [0; 32];
	arr.get_mut(..bytes.len())?.copy_from_slice(bytes);

	let limbs = [
		u64::from_le_bytes(arr[  .. 8].try_into().ok()?),
		u64::from_le_bytes(arr[ 8..16].try_into().ok()?),
		u64::from_le_bytes(arr[16..24].try_into().ok()?),
		u64::from_le_bytes(arr[24..  ].try_into().ok()?),
	];

	Fq::from_bigint(BigInt::new(limbs))
}

#[test]
#[cfg_attr(debug_assertions, ignore = "Slow, run only in release")]
fn test_proof()
{
	const TESTS_DIR: &str = "utests/tornado/generated";

	let tests = read_dir(TESTS_DIR).unwrap().filter_map(|entry| {
		let path = entry.unwrap().path();
		path.extension().is_some_and(|ext| ext == "wtns").then_some(path)
	});

	for test in tests {
		let witness: Vec<_> = read(&test).unwrap().chunks(32)
			.map(|b| Fr::from_le(b).unwrap()).collect();
		let proof = Proof::new(&KEY, &witness, 2.into(), 3.into());

		let exp: Vec<_> = read(test.with_extension("prf")).unwrap()
			.chunks(32).map(|b| fq_from_le(b).unwrap()).collect();
		let exp = Proof {
			a: G1Affine::new(exp[0], exp[1]),
			b: G2Affine::new(
				Fq2::new(exp[2], exp[3]),
				Fq2::new(exp[4], exp[5]),
			),
			c: G1Affine::new(exp[6], exp[7]),
		};

		assert_eq!(proof, exp);
	}
}
