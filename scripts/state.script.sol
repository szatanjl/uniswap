// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.33;

import { BaseScript, console } from "./BaseScript.sol";

contract StateScript is BaseScript
{
	function run() public view
	{
		state();
	}

	// slither-disable-next-line calls-loop
	function runAll() public
	{
		for (uint256 i = 0; i < CHAINS.length; i++) {
			console.log("=== ", CHAINS[i].name);
			vm.createSelectFork(CHAINS[i].name);
			state();
			console.log();
		}
	}
}
