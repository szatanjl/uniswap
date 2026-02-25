// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.33;

import { Script, console } from "std-ext/Script.sol";
import { StateUtils } from "./utils/StateUtils.sol";

contract StateScript is Script, StateUtils
{
	function run() public view
	{
		state();
	}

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
