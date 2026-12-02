// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.27;

import { Strings } from "std/contracts/utils/Strings.sol";
import { Script } from "std-ext/Script.sol";
import { LP3 } from "src/LP3.sol";

contract Config is Script
{

bytes32 constant _INIT_CODE_HASH_UNISWAP3 =
	0xe34f199b19b2b4f47f68442619d555527d244f78a3297ea89325f843f87b8b54;
bytes32 constant _INIT_CODE_HASH_LP3 =
	0xcc59670d0293128b2357b8dd5dbb3c768869e5a606438b0f421953e2e57c9a8d;

// forge-lint: disable-next-item(unsafe-cheatcode)
// slither-disable-next-line constable-states
string _CONFIG = vm.readFile("foundry.toml");

constructor()
{
	// slither-disable-next-line too-many-digits
	bytes32 hash = keccak256(type(LP3).creationCode);
	require(hash == _INIT_CODE_HASH_LP3, "Invalid LP3 code hash");
}

function _account(string memory name) internal view returns (address)
{
	string memory key = string.concat(".external.accounts.", name);

	return vm.parseTomlAddress(_CONFIG, key);
}

function _token(string memory name) internal view returns (address)
{
	string memory chain = vm.getChain(vm.getChainId()).name;
	string memory key = string.concat(".external.", chain, ".", name);

	return vm.parseTomlAddress(_CONFIG, key);
}

function _pool3(address token0, address token1, uint24 fee) internal view returns (address)
{
	require(fee == 100 || fee == 500 || fee == 3000 || fee == 10000, "Invalid fee");

	address factory = _token("uniswap3.factory");
	bytes32 salt = token0 < token1 ?
		keccak256(abi.encode(token0, token1, fee)) :
		keccak256(abi.encode(token1, token0, fee));

	return vm.computeCreate2Address(salt, _INIT_CODE_HASH_UNISWAP3, factory);
}

function _pool3(string memory name) internal view returns (address, bytes32)
{
	string[4] memory split = _split(name);
	address token0 = _token(split[0]);
	address token1 = _token(split[1]);
	uint24 fee =
		Strings.equal(split[2], "001") ? 100 :
		Strings.equal(split[2], "005") ? 500 :
		Strings.equal(split[2], "03") ? 3000 :
		Strings.equal(split[2], "1") ? 10000 :
		0;

	address addr = _pool3(token0, token1, fee);
	bytes32 id = keccak256(bytes(split[3]));

	return (addr, id);
}

function _lp3(string memory name) internal view returns (address)
{
	address admin = _account("ADMIN");
	(address pool, bytes32 salt) = _pool3(name);
	// slither-disable-next-line too-many-digits
	bytes32 hash = keccak256(abi.encodePacked(
		type(LP3).creationCode,
		abi.encode(pool, admin)
	));

	return vm.computeCreate2Address(salt, hash);
}

function _split(string memory name_) internal pure returns (string[4] memory)
{
	string[4] memory split = ["", "", "", ""];
	uint256 s = 0;

	bytes memory name = bytes(name_);
	uint256 len = name.length;
	uint256 k = 0;

	for (uint256 i = 0; i <= len && s < 4; i++) {
		if (i >= len || name[i] == "-") {
			bytes memory part = new bytes(i - k);
			for (uint256 j = 0; j < i - k; j++) {
				part[j] = name[k + j];
			}
			split[s++] = string(part);
			k = i + 1;
		}
	}

	return split;
}

}
