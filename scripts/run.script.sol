// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.33;

import { Script, console } from "std-ext/Script.sol";
/// forge-lint: disable-next-line(unaliased-plain-import)
import "./utils/Utils.sol";

contract RunScript is Script, Utils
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
