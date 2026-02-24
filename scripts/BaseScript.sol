// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.33;

import { Strings } from "std/contracts/utils/Strings.sol";
import { Script, console } from "std-ext/Script.sol";
import { IERC20, IUniswapV3Pool, LiquidityProvider, Math, SafeERC20, TickMath } from "src/LiquidityProvider.sol";
import { SafeCast, Swap } from "src/Swap.sol";
import { Config } from "./Config.sol";
import { ITornado } from "./utils/ITornado.sol";
import { IWETH } from "./utils/IWETH.sol";

// slither-disable-start calls-loop,dead-code

contract BaseScript is Script, Config
{
	uint160 constant SWAP_RANGE = 79247967079631601766367806747;  // 0.05%

	function state() internal view
	{
		console.log("--- ACCOUNTS");
		uint256 alen = ACCOUNTS.length;
		for (uint256 i = 0; i < alen; i++) {
			_state(ACCOUNTS[i]);
			console.log();
		}

		console.log("--- TORNADOS");
		Tornado_[] storage tornados = chain().tornados;
		uint256 tlen = tornados.length;
		for (uint256 i = 0; i < tlen; i++) {
			uint256 amount = tornados[i].amount;
			uint256 deposits = tornados[i].addr.balance / amount;
			console.log("     %18e \t %d", amount, deposits);
		}
		console.log();

		address swap_ = chain().swap;
		console.log("--- SWAP \t//", swap_);
		console.log("     ETH\t", swap_.balance);

		Contract_[] storage tokens = chain().tokens;
		uint256 len = tokens.length;
		for (uint256 i = 0; i < len; i++) {
			uint256 amount = IERC20(tokens[i].addr).balanceOf(swap_);
			console.log("   ", tokens[i].name, "\t", amount);
		}
		console.log();

		Contract_[] storage lps = chain().lps;
		console.log("--- LPS");
		uint256 llen = lps.length;
		for (uint256 i = 0; i < llen; i++) {
			_state(lps[i]);
			console.log();
		}
	}

	function chain() internal view returns (Chain_ storage)
	{
		uint256 len = CHAINS.length;
		for (uint256 i = 0; i < len; i++) {
			if (CHAINS[i].chainid == block.chainid) {
				return CHAINS[i];
			}
		}

		revert("Chain not found");
	}

	function lp(string memory name) internal view returns (LiquidityProvider)
	{
		Contract_[] storage lps = chain().lps;
		uint256 len = lps.length;
		for (uint256 i = 0; i < len; i++) {
			if (Strings.equal(lps[i].name, name)) {
				return LiquidityProvider(lps[i].addr);
			}
		}

		revert("LiquidityProvider not found");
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

	// slither-disable-next-line cyclomatic-complexity
	function transfer(
		uint256 sender,
		string memory recipientName,
		uint256 amount,
		string memory tokenName
	) internal
	{
		address token = address(0);

		Contract_[] storage tokens = chain().tokens;

		if (!Strings.equal(tokenName, "ETH")) {
			uint256 len = tokens.length;
			for (uint256 i = 0; i < len; i++) {
				if (Strings.equal(tokens[i].name, tokenName)) {
					token = tokens[i].addr;
				}
			}

			require(token != address(0), "Token not found");
		}

		address recipient = address(0);
		address token0 = address(0);
		address token1 = address(0);

		Contract_[] storage lps = chain().lps;
		uint256 llen = lps.length;
		for (uint256 i = 0; i < llen; i++) {
			if (Strings.equal(lps[i].name, recipientName)) {
				recipient = lps[i].addr;
				token0 = address(LiquidityProvider(recipient).TOKEN0());
				token1 = address(LiquidityProvider(recipient).TOKEN1());
			}
		}

		uint256 alen = ACCOUNTS.length;
		for (uint256 i = 0; i < alen; i++) {
			if (Strings.equal(ACCOUNTS[i].name, recipientName)) {
				recipient = ACCOUNTS[i].addr;
				token0 = token;
				token1 = token;
			}
		}

		if (Strings.equal(recipientName, "WETH")) {
			uint256 len = tokens.length;
			for (uint256 i = 0; i < len; i++) {
				if (Strings.equal(tokens[i].name, "WETH")) {
					recipient = tokens[i].addr;
				}
			}
			token1 = recipient;
		}

		require(recipient != address(0), "Recipient not found");

		if (token != token0 && token != token1) {
			revert(string.concat(
				"Cannot send ", tokenName, " to ", recipientName
			));
		}

		if (Strings.equal(tokenName, "ETH")) {
			vm.broadcast(sender);
			// slither-disable-next-line low-level-calls
			(bool result,) = recipient.call{ value: amount }("");
			require(result, "Transfer failed");
		} else if (Strings.equal(recipientName, "WETH")) {
			vm.broadcast(sender);
			IWETH(token).withdraw(amount);
		} else {
			vm.broadcast(sender);
			SafeERC20.safeTransfer(IERC20(token), recipient, amount);
		}
	}

	function transferAll(
		uint256 sender,
		string memory recipientName,
		string memory tokenName
	) internal
	{
		address addr = vm.addr(sender);
		uint256 amount = 0;

		if (Strings.equal(tokenName, "ETH")) {
			amount = addr.balance;
		} else {
			Contract_[] storage tokens = chain().tokens;
			uint256 len = tokens.length;
			for (uint256 i = 0; i < len; i++) {
				if (Strings.equal(tokens[i].name, tokenName)) {
					amount = IERC20(tokens[i].addr).balanceOf(addr);
				}
			}
		}

		return transfer(sender, recipientName, amount, tokenName);
	}

	function deploy(
		uint256 admin,
		string memory poolName
	) internal returns (LiquidityProvider)
	{
		address recipient = address(0);
		uint256 alen = ACCOUNTS.length;
		for (uint256 i = 0; i < alen; i++) {
			if (Strings.equal(ACCOUNTS[i].name, "RECIPIENT")) {
				recipient = ACCOUNTS[i].addr;
			}
		}

		require(recipient != address(0), "Recipient not found");

		address pool = address(0);
		Contract_[] storage pools = chain().pools;
		uint256 plen = pools.length;
		for (uint256 i = 0; i < plen; i++) {
			if (Strings.equal(pools[i].name, poolName)) {
				pool = pools[i].addr;
			}
		}

		require(pool != address(0), "Pool not found");

		vm.broadcast(admin);
		return new LiquidityProvider(pool, recipient);
	}

	function withdraw(
		uint256 recipient,
		string memory lpName,
		uint256 amount,
		string memory tokenName
	) internal
	{
		LiquidityProvider lp_ = lp(lpName);
		address token = address(0);

		Contract_[] storage tokens = chain().tokens;
		uint256 len = tokens.length;
		for (uint256 i = 0; i < len; i++) {
			if (Strings.equal(tokens[i].name, tokenName)) {
				token = tokens[i].addr;
			}
		}

		require(token != address(0), "Token not found");

		if (token == address(lp_.TOKEN0())) {
			vm.broadcast(recipient);
			require(lp_.withdraw0(amount), "Transfer failed");
		} else if (token == address(lp_.TOKEN1())) {
			vm.broadcast(recipient);
			require(lp_.withdraw1(amount), "Transfer failed");
		} else {
			revert("Invalid token");
		}
	}

	function deploySwap(uint256 admin) internal returns (Swap)
	{
		vm.broadcast(admin);
		return new Swap(chain().factory);
	}

	// slither-disable-next-line cyclomatic-complexity
	function swap(
		uint256 admin,
		uint256 sender,
		string memory recipientName,
		uint256 amount,
		string memory tokenInName,
		string memory tokenOutName,
		string memory poolName
	) internal
	{
		address tokenIn = address(0);
		address tokenOut = address(0);
		{
			Contract_[] storage tokens = chain().tokens;
			uint256 len = tokens.length;
			for (uint256 i = 0; i < len; i++) {
				if (Strings.equal(tokens[i].name, tokenInName)) {
					tokenIn = tokens[i].addr;
				}
				if (Strings.equal(tokens[i].name, tokenOutName)) {
					tokenOut = tokens[i].addr;
				}
			}

			require(tokenIn != address(0), "TokenIn not found");
			require(tokenOut != address(0), "TokenOut not found");
			require(tokenIn != tokenOut, "TokenIn must be different than TokenOut");
		}

		address recipient = address(0);
		{
			address token0_ = address(0);
			address token1_ = address(0);

			Contract_[] storage lps = chain().lps;
			uint256 llen = lps.length;
			for (uint256 i = 0; i < llen; i++) {
				if (Strings.equal(lps[i].name, recipientName)) {
					recipient = lps[i].addr;
					token0_ = address(LiquidityProvider(recipient).TOKEN0());
					token1_ = address(LiquidityProvider(recipient).TOKEN1());
				}
			}

			uint256 alen = ACCOUNTS.length;
			for (uint256 i = 0; i < alen; i++) {
				if (Strings.equal(ACCOUNTS[i].name, recipientName)) {
					recipient = ACCOUNTS[i].addr;
					token0_ = tokenOut;
					token1_ = tokenOut;
				}
			}

			require(recipient != address(0), "Recipient not found");

			if (tokenOut != token0_ && tokenOut != token1_) {
				revert(string.concat(
					"Cannot send ", tokenOutName, " to ", recipientName
				));
			}
		}

		address pool = address(0);
		address token0 = address(0);
		{
			Contract_[] storage pools = chain().pools;
			uint256 len = pools.length;
			for (uint256 i = 0; i < len; i++) {
				if (Strings.equal(pools[i].name, poolName)) {
					pool = pools[i].addr;
				}
			}

			require(pool != address(0), "Pool not found");

			token0 = IUniswapV3Pool(pool).token0();
			address token1 = IUniswapV3Pool(pool).token1();

			require(
				(tokenIn == token0 && tokenOut == token1) ||
				(tokenIn == token1 && tokenOut == token0),
				string.concat(
					"Cannot swap ", tokenInName, " to ",
					tokenOutName, " using ", poolName
				)
			);
		}

		address swap_ = chain().swap;

		vm.broadcast(sender);
		SafeERC20.safeTransfer(IERC20(tokenIn), swap_, amount);

		vm.broadcast(admin);
		(int256 amount0, int256 amount1) =
			Swap(swap_).swap(recipient, pool, tokenOut, SWAP_RANGE);

		if (tokenIn == token0) {
			amount1 = -amount1;
		} else {
			(amount0, amount1) = (amount1, -amount0);
		}

		console.log(
			string.concat("SWAP (", poolName, ") ", tokenInName, " -> ", tokenOutName, ":"),
			SafeCast.toUint256(amount0),
			SafeCast.toUint256(amount1)
		);

		require(amount == SafeCast.toUint256(amount0), "Run out of liquidity");
	}

	function tornadoCreateNote(
		string memory mnemonic,
		uint16 index,
		uint256 amount
	) internal returns (
		uint248 nullifier,
		uint248 secret,
		bytes32 commitment
	)
	{
		uint256 seed = amount ^ block.chainid;
		seed = (seed >> 128) ^ seed;
		seed = (seed >>  64) ^ seed;
		seed = (seed >>  32) ^ seed;
		seed = (seed >>  16) ^ seed;
		uint32 idx = uint32(((seed << 16) | index) << 1);

		/// forge-lint: disable-next-line(unsafe-cheatcode)
		nullifier = uint248(vm.deriveKey(mnemonic, idx));
		/// forge-lint: disable-next-line(unsafe-cheatcode)
		secret = uint248(vm.deriveKey(mnemonic, idx + 1));

		string[] memory cmd = new string[](2);
		cmd[0] = "./scripts/utils/pedersen_hash.js";
		cmd[1] = Strings.toHexString(abi.encodePacked(nullifier, secret));
		/// forge-lint: disable-next-line(unsafe-cheatcode)
		commitment = bytes32(vm.ffi(cmd));

		console.log("Tornado note: tornado-eth-%18e-%d-%s",
			amount, block.chainid, cmd[1]);
		console.log("Tornado invoice: tornadoInvoice-eth-%18e-%d-%s",
			amount, block.chainid, Strings.toHexString(abi.encode(commitment)));
	}

	function tornadoDeposit(
		uint256 sender,
		uint256 amount,
		bytes32 commitment
	) internal
	{
		Tornado_[] storage tornados = chain().tornados;
		uint256 len = tornados.length;
		for (uint256 i = 0; i < len; i++) {
			if (tornados[i].amount == amount) {
				vm.broadcast(sender);
				ITornado(tornados[i].addr).deposit{ value: amount }(commitment);
				return;
			}
		}

		revert("Tornado not found");
	}

	function _state(Account_ storage account) private view
	{
		console.log(account.name, "\t//", account.addr);
		console.log("     ETH\t", account.addr.balance);

		Contract_[] storage tokens = chain().tokens;
		uint256 len = tokens.length;
		for (uint256 i = 0; i < len; i++) {
			uint256 amount = IERC20(tokens[i].addr).balanceOf(account.addr);
			console.log("   ", tokens[i].name, "\t", amount);
		}
	}

	function _state(Contract_ storage lpContract) private view
	{
		console.log(lpContract.name, "\t//", lpContract.addr);
		LiquidityProvider lp_ = LiquidityProvider(lpContract.addr);

		string memory token0Name = "ERROR";
		string memory token1Name = "ERROR";
		{
			address token0 = address(lp_.TOKEN0());
			address token1 = address(lp_.TOKEN1());

			Contract_[] storage tokens = chain().tokens;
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

// slither-disable-end calls-loop,dead-code
