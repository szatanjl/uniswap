// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.30;

import { BaseScript, console } from "./BaseScript.sol";

contract RunScript is BaseScript
{
	function run() public view
	{
		console.log("=== BEFORE");
		state();
		console.log();

		console.log("=== RUN");
		// HERE

		console.log();
		console.log("=== AFTER");
		state();
	}
}
