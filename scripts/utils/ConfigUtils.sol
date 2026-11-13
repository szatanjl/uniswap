// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { Script } from "std-ext/Script.sol";
import { Strings } from "std/contracts/utils/Strings.sol";
import { IERC20, LiquidityProvider3 } from "src/LiquidityProvider3.sol";
import { Config } from "scripts/Config.sol";

contract ConfigUtils is Script, Config
{
	function account(string memory name) internal view returns (address)
	{
		uint256 len = ACCOUNTS.length;
		for (uint256 i = 0; i < len; i++) {
			if (Strings.equal(ACCOUNTS[i].name, name)) {
				return ACCOUNTS[i].addr;
			}
		}

		revert(string.concat("Account ", name, " not found"));
	}

	function privkey(string memory name) internal returns (uint256)
	{
		uint256 len = ACCOUNTS.length;
		for (uint256 i = 0; i < len; i++) {
			if (Strings.equal(ACCOUNTS[i].name, name)) {
				string memory pass = vm.promptSecret(
					string.concat(name, " password")
				);

				bytes32 hash = ACCOUNTS[i].hash;
				if (hash != 0 && hash != sha256(bytes(pass))) {
					revert("Invalid password");
				}

				/// forge-lint: disable-next-line(unsafe-cheatcode)
				return vm.deriveKey(pass, 0);
			}
		}

		revert("Account not found");
	}

	function token(string memory name) internal view returns (IERC20)
	{
		Contract_[] storage tokens = _chain().tokens;
		uint256 len = tokens.length;
		for (uint256 i = 0; i < len; i++) {
			if (Strings.equal(tokens[i].name, name)) {
				return IERC20(tokens[i].addr);
			}
		}

		revert(string.concat("Token ", name, " not found"));
	}

	function lp(string memory name) internal view returns (LiquidityProvider3)
	{
		Contract_[] storage lps = _chain().lps;
		uint256 len = lps.length;
		for (uint256 i = 0; i < len; i++) {
			if (Strings.equal(lps[i].name, name)) {
				return LiquidityProvider3(lps[i].addr);
			}
		}

		revert(string.concat("LiquidityProvider3 ", name, " not found"));
	}

	function _chain() internal view returns (Chain_ storage)
	{
		uint256 len = CHAINS.length;
		for (uint256 i = 0; i < len; i++) {
			if (CHAINS[i].chainid == block.chainid) {
				return CHAINS[i];
			}
		}

		revert(string.concat(
			"Chain ", Strings.toString(block.chainid), " not found"
		));
	}

	function _recipient(
		string memory name,
		string memory tokenName
	) internal view returns (address)
	{
		uint256 alen = ACCOUNTS.length;
		for (uint256 i = 0; i < alen; i++) {
			if (Strings.equal(ACCOUNTS[i].name, name)) {
				return ACCOUNTS[i].addr;
			}
		}

		address lpAddr = address(0);
		Contract_[] storage lps = _chain().lps;
		uint256 llen = lps.length;
		for (uint256 i = 0; i < llen; i++) {
			if (Strings.equal(lps[i].name, name)) {
				lpAddr = lps[i].addr;
			}
		}

		require(
			lpAddr != address(0),
			string.concat("Recipient ", name, " not found")
		);

		address tokenAddr = address(0);
		if (!Strings.equal(tokenName, "ETH")) {
			tokenAddr = address(token(tokenName));
		}

		address token0 = address(LiquidityProvider3(lpAddr).TOKEN0());
		address token1 = address(LiquidityProvider3(lpAddr).TOKEN1());

		require(
			tokenAddr == token0 || tokenAddr == token1,
			string.concat("Cannot send ", tokenName, " to ", name)
		);

		return lpAddr;
	}

	function _pool(
		address token0,
		address token1,
		uint24 fee
	) internal view returns (address)
	{
		bytes32 init_hash = 0xe34f199b19b2b4f47f68442619d555527d244f78a3297ea89325f843f87b8b54;
		bytes32 hash = token0 < token1 ?
			keccak256(abi.encode(token0, token1, fee)) :
			keccak256(abi.encode(token1, token0, fee));

		return address(uint160(uint256(keccak256(abi.encodePacked(
			hex"ff",
			_chain().factory,
			hash,
			init_hash
		)))));
	}
}
