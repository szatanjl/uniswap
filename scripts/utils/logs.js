#!/usr/bin/env node

const { readFileSync } = require("node:fs");
const { ethers } = require("ethers");
const toml = require("toml");

const ABIS = {
	tornado: [
		"event Deposit(bytes32 indexed,uint32,uint256)",
		"event Withdrawal(address,bytes32,address indexed,uint256)",
	],
};

const PARSERS = {
	tornado: parseTornado,
};

function parseTornado(log)
{
	if (log.name === "Deposit") {
		return [log.args[1], log.args[0]];
	} else if (log.name === "Withdrawal") {
		return [log.args[1]];
	} else {
		throw new Error(`Unknown event ${log.name}`);
	}
}

async function main()
{
	const [_1, _2, type, chain, address, fromBlock, toBlock] = process.argv;

	const config = toml.parse(readFileSync("foundry.toml"));
	const url = config.rpc_endpoints[chain];
	const rpc = new ethers.JsonRpcProvider(url);
	const contract = new ethers.Contract(address, ABIS[type], rpc);

	const filter = ABIS[type].map((event) => {
		return contract.interface.getEvent(event).topicHash;
	});
	const logs = await contract.queryFilter(
		filter.length > 1 ? [filter] : filter,
		Number(fromBlock),
		Number(toBlock),
	);

	const blocks = {};

	for (const log of logs) {
		if (!(log.blockHash in blocks)) {
			blocks[log.blockHash] = await log.getBlock();
		}
		const parsedLog = contract.interface.parseLog(log);
		process.stdout.write([
			blocks[log.blockHash].date.toISOString(),
			parsedLog.name,
			...PARSERS[type](parsedLog),
			"#",
			log.blockNumber,
			log.blockHash,
			log.transactionHash,
		].join(" ") + "\n");
	}
}
main();
