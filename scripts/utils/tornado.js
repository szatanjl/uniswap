#!/usr/bin/env node

const { readFileSync } = require("node:fs");
const { open } = require("node:fs/promises");
const { buildMimcSponge, buildPedersenHash } = require("circomlibjs");
const { MerkleTree } = require("fixed-merkle-tree");
const { Circuit } = require("snarkjs");
const { buildGroth16 } = require("websnark");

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

async function merkleTree(chain, addr)
{
	const leaves = [];
	const fd = await open(`logs/${chain}/tornado/${chain}.tornado.${addr}.logs`);
	for await (const line of fd.readLines()) {
		const args = line.trim().replace(/ +/, " ").split(" ");
		if (args[1] === "Deposit") {
			leaves.push(args[3]);
		}
	}
	await fd.close();

	const pedersen = await buildPedersenHash();
	const sponge = await buildMimcSponge();
	const hashFunction = (x, y) => {
		const hash = sponge.multiHash([x, y]);
		const result = pedersen.babyJub.F.fromMontgomery(hash);
		return toHex(result);
	};

	return new MerkleTree(20, leaves, {
		hashFunction,
		zeroElement: "0x2fe54c60d3acabf3343a35b6eba15db4821b340f76e741e2249685ed4899af6c",
	});
}

async function proof(tree, nullifier, secret, recipient)
{
	const nullifierHash = await pedersenHash(nullifier);
	const commitment = await pedersenHash(nullifier, secret);
	const treeProof = tree.proof(commitment);

	const input = {
		root: treeProof.pathRoot,
		nullifierHash,
		recipient,
		relayer: 0,
		fee: 0,
		refund: 0,

		nullifier: toHex(nullifier),
		secret: toHex(secret),
		pathElements: treeProof.pathElements,
		pathIndices: treeProof.pathIndices,
	};
	const circuit = new Circuit(require("./tornado.json"));
	const witness = circuit.calculateWitness(input);

	const signals = Buffer.concat(witness.map((x) => {
		const hex = BigInt(x).toString(16).padStart(64, "0");
		return Buffer.from(hex, "hex").reverse();
	})).buffer;
	const key = readFileSync("./scripts/utils/tornado.key").buffer;
	const groth16 = await buildGroth16();
	const { pi_a, pi_b, pi_c } = await groth16.proof(signals, key);

	return "0x" +
		treeProof.pathRoot.replace(/^0x/, "") +
		nullifierHash.replace(/^0x/, "") +
		"0000000000000000000000000000000000000000000000000000000000000060" +
		"0000000000000000000000000000000000000000000000000000000000000100" +
		[
			pi_a[0], pi_a[1], pi_b[0][1], pi_b[0][0],
			pi_b[1][1], pi_b[1][0], pi_c[0], pi_c[1],
		].map((x) => BigInt(x).toString(16).padStart(64, "0")).join("");
}

const [_1, _2, cmd, nullifierRaw, secretRaw, chain, tornado, recipient] = process.argv;
const nullifier = Buffer.from(nullifierRaw.replace(/^0x/, ""), "hex");
const secret = Buffer.from(secretRaw.replace(/^0x/, ""), "hex");

if (cmd === "hash") {
	pedersenHash(nullifier, secret)
		.then((result) => process.stdout.write(result));
} else if (cmd === "proof") {
	merkleTree(chain, tornado)
		.then((tree) => proof(tree, nullifier, secret, recipient))
		.then((result) => {
			process.stdout.write(result);
			process.exit(0);
		});
} else {
	throw new Error(`Unknown command ${cmd}`);
}
