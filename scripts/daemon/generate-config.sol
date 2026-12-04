// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.27;

import { Config, Strings } from "scripts/utils/Config.sol";

contract GenerateScript is Config
{

function run() public
{
	string[] memory chains = vm.parseTomlKeys(_CONFIG, ".external");
	for (uint256 i = 0; i < chains.length; i++) {
		if (Strings.equal(chains[i], "daemon") ||
		    Strings.equal(chains[i], "accounts")) {
			continue;
		}
		vm.createSelectFork(chains[i]);

		string[] memory rpc = _get("rpc");
		string[] memory lp3 = _get("lp3");
		if (rpc.length <= 0 || lp3.length <= 0) {
			continue;
		}

		for (uint256 j = 0; j < lp3.length; j++) {
			lp3[j] = vm.toString(_lp3(lp3[j]));
		}

		vm.serializeString(chains[i], "rpc", rpc);
		string memory chain = vm.serializeString(chains[i], "lp3", lp3);
		vm.serializeString("config", chains[i], chain);
	}

	string memory privkey = vm.parseTomlString(_CONFIG, ".external.daemon.privkey");
	string memory smtp = vm.parseTomlString(_CONFIG, ".external.daemon.smtp");
	vm.serializeString("daemon", "privkey", privkey);
	string memory daemon = vm.serializeString("daemon", "smtp", smtp);

	string memory config = vm.serializeString("config", "daemon", daemon);
	vm.writeToml(config, "target/daemon/daemon.conf");
}

function _get(string memory name) private view returns (string[] memory)
{
	string memory chain = vm.getChain(vm.getChainId()).name;
	string memory key = string.concat(".external.", chain, ".", name);

	if (vm.keyExistsToml(_CONFIG, key)) {
		return vm.parseTomlStringArray(_CONFIG, key);
	} else {
		return new string[](0);
	}
}

}
