// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { IERC20, LiquidityProvider3, Math, TickMath } from "src/LiquidityProvider3.sol";
import { console } from "std-ext/console.sol";
import { ConfigUtils } from "./ConfigUtils.sol";

contract StateUtils is ConfigUtils
{
	function state() internal view
	{
		console.log("--- ACCOUNTS");
		uint256 alen = ACCOUNTS.length;
		for (uint256 i = 0; i < alen; i++) {
			_account(ACCOUNTS[i]);
			console.log();
		}

		console.log("--- TORNADOS");
		Tornado_[] storage tornados = _chain().tornados;
		uint256 tlen = tornados.length;
		for (uint256 i = 0; i < tlen; i++) {
			uint256 amount = tornados[i].amount;
			uint256 deposits = tornados[i].addr.balance / amount;
			console.log("     %18e \t %d", amount, deposits);
		}
		console.log();

		address swap = _chain().swap;
		console.log("--- SWAP \t #", swap);
		console.log("     ETH\t", swap.balance);

		Contract_[] storage tokens = _chain().tokens;
		uint256 len = tokens.length;
		for (uint256 i = 0; i < len; i++) {
			uint256 amount = IERC20(tokens[i].addr).balanceOf(swap);
			console.log("   ", tokens[i].name, "\t", amount);
		}
		console.log();

		Contract_[] storage lps = _chain().lps;
		console.log("--- LPS");
		uint256 llen = lps.length;
		for (uint256 i = 0; i < llen; i++) {
			_lp(lps[i]);
			console.log();
		}
	}

	function _account(Account_ storage account_) private view
	{
		console.log(account_.name, "\t #", account_.addr);
		console.log("     ETH\t", account_.addr.balance);

		Contract_[] storage tokens = _chain().tokens;
		uint256 len = tokens.length;
		for (uint256 i = 0; i < len; i++) {
			uint256 amount = IERC20(tokens[i].addr).balanceOf(account_.addr);
			console.log("   ", tokens[i].name, "\t", amount);
		}
	}

	function _lp(Contract_ storage lpContract) private view
	{
		console.log(lpContract.name, "\t #", lpContract.addr);
		LiquidityProvider3 lp_ = LiquidityProvider3(lpContract.addr);

		string memory token0Name = "ERROR";
		string memory token1Name = "ERROR";
		{
			address token0 = address(lp_.TOKEN0());
			address token1 = address(lp_.TOKEN1());

			Contract_[] storage tokens = _chain().tokens;
			uint256 len = tokens.length;
			for (uint256 i = 0; i < len; i++) {
				if (tokens[i].addr == token0) {
					token0Name = tokens[i].name;
				} else if (tokens[i].addr == token1) {
					token1Name = tokens[i].name;
				}
			}
		}

		{
			uint256 swapRange = lp_.SWAP_RANGE();
			swapRange = Math.mulShr(swapRange, swapRange * 1000000, 192);
			uint256 mintRange = TickMath.getSqrtRatioAtTick(lp_.MINT_RANGE());
			mintRange = Math.mulShr(mintRange, mintRange * 1000000, 192);
			uint256 mintThreshold = TickMath.getSqrtRatioAtTick(lp_.MINT_THRESHOLD());
			mintThreshold = Math.mulShr(mintThreshold, mintThreshold * 1000000, 192);

			console.log("    CONF  SR MR MT\t", swapRange, mintRange, mintThreshold);
		}

		(
			uint256 allNorm,
			uint256 all0,
			uint256 all1,
			uint256 free0,
			uint256 free1,
			uint128 liquidity,
			uint256 locked0,
			uint256 locked1,
			uint128 owed0,
			uint128 owed1
		) = lp_.state();

		console.log("    NORM \t\t", allNorm);
		console.log("    LIQ  \t\t", liquidity);
		console.log("    ALL  ", token0Name, "\t", all0);
		console.log("    ALL  ", token1Name, "\t", all1);
		console.log("    FREE ", token0Name, "\t", free0);
		console.log("    FREE ", token1Name, "\t", free1);
		console.log("    LOCK ", token0Name, "\t", locked0);
		console.log("    LOCK ", token1Name, "\t", locked1);
		console.log("    OWED ", token0Name, "\t", owed0);
		console.log("    OWED ", token1Name, "\t", owed1);
	}
}
