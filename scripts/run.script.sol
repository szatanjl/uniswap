// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.27;

// forge-lint: disable-next-item(unused-import)
import { LP3, LP3Math, LP3Utils } from "./utils/LP3Utils.sol";
import { State, console } from "./utils/State.sol";
import { Swap } from "./utils/Swap.sol";
import { Tornado } from "./utils/Tornado.sol";
import { Transfer } from "./utils/Transfer.sol";

contract RunScript is State, Transfer, Swap, Tornado, LP3Utils
{

function run() public
{
	console.log("=== BEFORE");
	state();
	console.log("\n");

	console.log("=== RUN");
	main();
	console.log("\n");

	console.log("=== AFTER");
	state();
}

function main() public
{
}

}
