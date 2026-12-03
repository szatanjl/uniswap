// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.27;

import { console } from "std-ext/console.sol";
import { IERC20, LP3, Math, TickMath } from "src/LP3.sol";
import { Config, Strings } from "./Config.sol";

contract State is Config
{

function state() internal view
{
	string memory chain = vm.getChain(vm.getChainId()).name;

	console.log("--- ACCOUNTS");
	string[] memory accounts = vm.parseTomlKeys(_CONFIG, ".external.accounts");
	uint256 alen = accounts.length;
	for (uint256 i = 0; i < alen; i++) {
		_accountState(accounts[i]);
		console.log("\n");
	}

	string memory tkey = string.concat(".external.", chain, ".tornado");
	if (vm.keyExistsToml(_CONFIG, tkey)) {
		console.log("--- TORNADO");
		string[] memory tornados = vm.parseTomlKeys(_CONFIG, tkey);
		uint256 tlen = tornados.length;
		for (uint256 i = 0; i < tlen; i++) {
			if (Strings.equal(tornados[i], "router")) {
				continue;
			}
			address tornado = _token(string.concat("tornado.", tornados[i]));
			uint256 denomination = ITornado(tornado).denomination();
			uint256 deposits = tornado.balance / denomination;
			console.log("     %s \t %d", tornados[i], deposits);
		}
		console.log("\n");
	}

	string memory lkey = string.concat(".external.", chain, ".lp3");
	if (vm.keyExistsToml(_CONFIG, lkey)) {
		console.log("--- LP3");
		string[] memory lp3s = vm.parseTomlStringArray(_CONFIG, lkey);
		uint256 llen = lp3s.length;
		for (uint256 i = 0; i < llen; i++) {
			_lp3State(lp3s[i]);
			console.log("\n");
		}
	}
}

function _accountState(string memory name) private view
{
	address addr = _account(name);
	console.log("   ", name, "\t #", addr);
	console.log("        ETH\t", addr.balance);

	if (Strings.equal(name, "OPERATOR")) {
		return;
	}

	console.log("       WETH\t", IERC20(_token("WETH")).balanceOf(addr));
	console.log("       USDC\t", IERC20(_token("USDC")).balanceOf(addr));

	if (!Strings.equal(name, "ADMIN")) {
		return;
	}

	string memory chain = vm.getChain(vm.getChainId()).name;
	string memory key = string.concat(".external.", chain);
	string[] memory tokens = vm.parseTomlKeys(_CONFIG, key);
	uint256 len = tokens.length;
	for (uint256 i = 0; i < len; i++) {
		if (Strings.equal(tokens[i], "uniswap3") ||
		    Strings.equal(tokens[i], "stargate") ||
		    Strings.equal(tokens[i], "tornado") ||
		    Strings.equal(tokens[i], "lp3") ||
		    Strings.equal(tokens[i], "rpc") ||
		    Strings.equal(tokens[i], "WETH") ||
		    Strings.equal(tokens[i], "USDC")) {
			continue;
		}
		uint256 amount = IERC20(_token(tokens[i])).balanceOf(addr);
		console.log("      ", tokens[i], "\t", amount);
	}
}

function _lp3State(string memory name) private view
{
	LP3 lp = LP3(_lp3(name));
	console.log("   ", name, "\t #", address(lp));

	string memory token0 = "ERROR";
	string memory token1 = "ERROR";
	{
		string[4] memory split = _split(name);
		address addr0 = _token(split[0]);
		address addr1 = _token(split[1]);
		token0 = addr0 < addr1 ? split[0] : split[1];
		token1 = addr0 < addr1 ? split[1] : split[0];
	}

	{
		string memory operator = lp.OPERATOR() != address(0) ? "++" : "--";
		string memory pool = address(lp.SWAP_POOL()) != address(lp.POOL()) ? "++" : "--";
		uint256 swapRange = lp.SWAP_RANGE();
		swapRange = Math.mulShr(swapRange, swapRange * 1_000_000, 192);
		uint256 mintRange = TickMath.getSqrtRatioAtTick(lp.MINT_RANGE());
		mintRange = Math.mulShr(mintRange, mintRange * 1_000_000, 192);
		uint256 mintThreshold = TickMath.getSqrtRatioAtTick(lp.MINT_THRESHOLD());
		mintThreshold = Math.mulShr(mintThreshold, mintThreshold * 1_000_000, 192);

		console.log(string.concat("        CONF  OP SP SR MR MT\t",
			operator, " ", pool), swapRange, mintRange, mintThreshold);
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
	) = lp.state();

	console.log("        NORM \t\t", allNorm);
	console.log("        LIQ  \t\t", liquidity);
	console.log("        ALL  ", token0, "\t", all0);
	console.log("        ALL  ", token1, "\t", all1);
	console.log("        FREE ", token0, "\t", free0);
	console.log("        FREE ", token1, "\t", free1);
	console.log("        LOCK ", token0, "\t", locked0);
	console.log("        LOCK ", token1, "\t", locked1);
	console.log("        OWED ", token0, "\t", owed0);
	console.log("        OWED ", token1, "\t", owed1);
}

}

interface ITornado
{

function denomination() external view returns (uint256);

}
