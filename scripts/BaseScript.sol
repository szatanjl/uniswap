// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.30;

import { Script, console } from "testing/Script.sol";
import { IERC20, LiquidityProvider } from "src/LiquidityProvider.sol";
import { Config } from "./Config.sol";

contract BaseScript is Script, Config
{
	function state() internal view
	{
		console.log("--- ACCOUNTS");
		for (uint256 i = 0; i < ACCOUNTS.length; i++) {
			_state(ACCOUNTS[i]);
			console.log();
		}

		Contract_[] storage lps = chain().lps;
		console.log("--- LPS");
		for (uint256 i = 0; i < lps.length; i++) {
			_state(lps[i]);
			console.log();
		}
	}

	function chain() internal view returns (Chain_ storage)
	{
		for (uint256 i = 0; i < CHAINS.length; i++) {
			if (CHAINS[i].chainid == block.chainid) {
				return CHAINS[i];
			}
		}

		revert("Chain not found");
	}

	function _state(Account_ storage account) private view
	{
		console.log(account.name, "\t//", account.addr);
		console.log("     ETH\t", account.addr.balance);

		Contract_[] storage tokens = chain().tokens;
		for (uint256 i = 0; i < tokens.length; i++) {
			uint256 amount = IERC20(tokens[i].addr).balanceOf(account.addr);
			console.log("   ", tokens[i].name, "\t", amount);
		}
	}

	function _state(Contract_ storage lp_) private view
	{
		console.log(lp_.name, "\t//", lp_.addr);

		address token0 = address(LiquidityProvider(lp_.addr).TOKEN0());
		address token1 = address(LiquidityProvider(lp_.addr).TOKEN1());

		string memory token0Name = "ERROR";
		string memory token1Name = "ERROR";
		Contract_[] storage tokens = chain().tokens;
		for (uint256 i = 0; i < tokens.length; i++) {
			if (tokens[i].addr == token0) {
				token0Name = tokens[i].name;
			} else if (tokens[i].addr == token1) {
				token1Name = tokens[i].name;
			}
		}

		console.log("   ", token0Name, "\t", IERC20(token0).balanceOf(lp_.addr));
		console.log("   ", token1Name, "\t", IERC20(token1).balanceOf(lp_.addr));
	}
}
