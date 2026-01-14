// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.30;

/// forge-lint: disable-next-line(unaliased-plain-import)
import "./BaseScript.sol";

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
