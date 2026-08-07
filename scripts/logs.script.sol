// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { Strings } from "std/contracts/utils/Strings.sol";
import { Script, console } from "std-ext/Script.sol";
import { Config } from "./Config.sol";
import { TornadoUtils } from "./utils/TornadoUtils.sol";

contract StateScript is Script, Config, TornadoUtils
{
	function run() public
	{
		for (uint256 i = 0; i < CHAINS.length; i++) {
			console.log("=== ", CHAINS[i].name);
			vm.createSelectFork(CHAINS[i].name);
			_tornados(CHAINS[i].tornados);
			//_lps(CHAINS[i].name, CHAINS[i].lps);
			//_pools(CHAINS[i].name, CHAINS[i].pools);
		}
	}

	function _tornados(Tornado_[] storage tornados) private
	{
		for (uint256 i = 0; i < tornados.length; i++) {
			console.log("--- TORNADO %18e", tornados[i].amount);
			_tornadoLogs(tornados[i].addr);
		}
	}

	function _lps(string storage chain, Contract_[] storage lps) private
	{
		for (uint256 i = 0; i < lps.length; i++) {
			console.log("---      LP", lps[i].name);
			string[] memory cmd = new string[](4);
			cmd[0] = "./scripts/utils/logs.sh";
			cmd[1] = "lp";
			cmd[2] = chain;
			cmd[3] = Strings.toHexString(lps[i].addr);
			/// forge-lint: disable-next-line(unsafe-cheatcode)
			vm.ffi(cmd);
		}
	}

	function _pools(string storage chain, Contract_[] storage pools) private
	{
		for (uint256 i = 0; i < pools.length; i++) {
			console.log("---    POOL", pools[i].name);
			string[] memory cmd = new string[](4);
			cmd[0] = "./scripts/utils/logs.sh";
			cmd[1] = "pool";
			cmd[2] = chain;
			cmd[3] = Strings.toHexString(pools[i].addr);
			/// forge-lint: disable-next-line(unsafe-cheatcode)
			vm.ffi(cmd);
		}
	}
}
