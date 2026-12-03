// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.27;

import { State, Strings, console } from "./utils/State.sol";

contract StateScript is State
{

function run() public view
{
	state();
}

function runAll() public
{
	string[] memory chains = vm.parseTomlKeys(_CONFIG, ".external");
	uint256 len = chains.length;

	for (uint256 i = 0; i < len; i++) {
		if (!Strings.equal(chains[i], "daemon") &&
		    !Strings.equal(chains[i], "accounts")) {
			console.log("===", chains[i]);
			vm.createSelectFork(chains[i]);
			state();
			console.log("\n");
		}
	}
}

}
