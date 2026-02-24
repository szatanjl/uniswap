#!/usr/bin/env node

const { buildPedersenHash } = require("circomlibjs");

function main(pedersen)
{
	const data = Buffer.from(process.argv[2].replace(/^0x/, ""), "hex");

	const hash = pedersen.hash(data);
	const point = pedersen.babyJub.unpackPoint(hash)[0];
	const result = pedersen.babyJub.F.fromMontgomery(point).reverse();

	process.stdout.write(Buffer.from(result).toString("hex"));
}

buildPedersenHash().then(main);
