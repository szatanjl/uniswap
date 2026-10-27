#!/usr/bin/env node

const crypto = require("node:crypto");
const { readFileSync, writeFileSync } = require("node:fs");
const { buildMimcSponge, buildPedersenHash } = require("circomlibjs");
const { MerkleTree } = require("fixed-merkle-tree");
const { Circuit } = require("snarkjs");
const { buildGroth16 } = require("websnark");
const circuitRaw = require("./circuit.json");

function derive(input, len)
{
	return crypto.hash("sha256", input, "buffer").slice(0, len);
}

function toHex(data)
{
	return "0x" + Buffer.from(data).reverse().toString("hex");
}

async function pedersenHash(...data)
{
	const pedersen = await buildPedersenHash();
	const hash = pedersen.hash(Buffer.concat(data));
	const point = pedersen.babyJub.unpackPoint(hash)[0];
	const result = pedersen.babyJub.F.fromMontgomery(point);

	return toHex(result);
}

async function merkleTree(commitment)
{
	const pedersen = await buildPedersenHash();
	const sponge = await buildMimcSponge();
	const leaves = [1, 2, 3, 4, commitment];
	const zeroElement = "0x2fe54c60d3acabf3343a35b6eba15db4821b340f76e741e2249685ed4899af6c";
	const hashFunction = (x, y) => {
		const hash = sponge.multiHash([x, y]);
		const result = pedersen.babyJub.F.fromMontgomery(hash);
		return toHex(result);
	};

	return new MerkleTree(20, leaves, { zeroElement, hashFunction });
}

async function witness(nullifier, secret, recipient, relayer, fee)
{
	const nullifierHash = await pedersenHash(nullifier);
	const commitment = await pedersenHash(nullifier, secret);
	const tree = await merkleTree(commitment);
	const treeProof = tree.proof(commitment);

	const input = {
		root: treeProof.pathRoot,
		nullifierHash,
		recipient: toHex(recipient),
		relayer: toHex(relayer),
		fee: toHex(fee),
		refund: 0,

		nullifier: toHex(nullifier),
		secret: toHex(secret),
		pathElements: treeProof.pathElements,
		pathIndices: treeProof.pathIndices,
	};

	const circuit = new Circuit(circuitRaw);
	const len = circuit.nVars * 32;
	circuit.nVars = circuit.nSignals;
	const wtns_raw = circuit.calculateWitness(input);

	const wtns = Buffer.concat(wtns_raw.map((x) => {
		const hex = BigInt(x).toString(16).padStart(64, "0");
		return Buffer.from(hex, "hex").reverse();
	}));

	return { wtns, len };
}

async function proof(wtns, len)
{
	let idx = 2;
	crypto.randomBytes = (len) => {
		let buf = Buffer.alloc(len);
		buf[0] = idx++;
		return buf;
	};

	const key = readFileSync("key.bin");
	const groth16 = await buildGroth16();
	const prf = await groth16.proof(wtns.buffer.slice(0, len), key.buffer);
	const arr = [
		prf.pi_a[0], prf.pi_a[1],
		prf.pi_b[0][0], prf.pi_b[0][1],
		prf.pi_b[1][0], prf.pi_b[1][1],
		prf.pi_c[0], prf.pi_c[1],
	];

	return Buffer.concat(arr.map((x) => {
		const hex = BigInt(x).toString(16).padStart(64, "0");
		return Buffer.from(hex, "hex").reverse();
	}));
}

async function main()
{
	const seed = process.argv[2] || 0;
	const nullifier = derive(seed, 31);
	const secret = derive(nullifier, 31);
	const recipient = derive(secret, 20);
	const relayer = seed % 2 !== 0 ? derive(recipient, 20) : [0];
	const fee = seed % 2 !== 0 ? derive(relayer, 31) : [0];

	const { wtns, len } = await witness(nullifier, secret, recipient, relayer, fee);
	const prf = await proof(wtns, len);

	writeFileSync("wtns", wtns);
	writeFileSync("prf", prf);

	process.exit(0);
}
main();
