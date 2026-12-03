#[cfg(test)]
#[path = "../../utests/tornado/merkle_tree.rs"]
mod tests;

use alloy::primitives::keccak256;
use ark_bn254::Fr;
use ark_ff::{AdditiveGroup as _, Field as _};

use super::{circuit::MIMC_CONSTS, fr_ext::FrExt as _};

#[derive(Debug, Clone)]
pub struct MerkleTree {
	tree: Vec<Fr>,
	len: usize,
}

#[derive(Debug, Clone)]
pub struct MerkleTreePath {
	pub root: Fr,
	pub elements: Vec<Fr>,
	pub indices: Vec<Fr>,
}

impl MerkleTree
{

pub fn new(leaves: Vec<Fr>) -> Self
{
	let zero = Fr::from_hash(keccak256(b"tornado"));
	let len = leaves.len();

	let mut tree = leaves;
	tree.reserve_exact(len.next_power_of_two() * 2 - 1 - len);
	tree.resize(len.next_power_of_two(), zero);

	let mut i = 0;
	while let (Some(x), Some(y)) = (tree.get(i), tree.get(i + 1)) {
		tree.push(mimc_hash(*x, *y));
		i += 2;
	}

	Self { tree, len }
}

#[expect(clippy::indexing_slicing, reason = "Never panics or bug")]
#[expect(clippy::manual_div_ceil, reason = "False positive")]
pub fn path(&self, leaf: &Fr, len: usize) -> Option<MerkleTreePath>
{
	let mut i = self.tree.iter().take(self.len).position(|x| x == leaf)?;
	let mut root = *self.tree.last()?;
	let mut elements = Vec::with_capacity(len);
	let mut indices = Vec::with_capacity(len);
	let mut zero = Fr::from_hash(keccak256(b"tornado"));

	while i + 1 < self.tree.len() {
		let (el, idx) = if i % 2 == 0 {
			(self.tree[i + 1], Fr::ZERO)
		} else {
			(self.tree[i - 1], Fr::ONE)
		};
		elements.push(el);
		indices.push(idx);

		i = (i + self.tree.len() + 1) / 2;
		zero = mimc_hash(zero, zero);
	}

	for _ in elements.len()..len {
		elements.push(zero);
		indices.push(Fr::ZERO);
		root = mimc_hash(root, zero);
		zero = mimc_hash(zero, zero);
	}

	Some(MerkleTreePath { root, elements, indices })
}

}

fn mimc_hash(x: Fr, y: Fr) -> Fr
{
	let (cx, cy) = mimc_feistel(x, Fr::ZERO);

	mimc_feistel(cx + y, cy).0
}

fn mimc_feistel(mut x: Fr, mut y: Fr) -> (Fr, Fr)
{
	for c in MIMC_CONSTS.iter() {
		let t = x + c;
		let t = t.square().square() * t + y;
		y = x;
		x = t;
	}

	(y, x)
}
