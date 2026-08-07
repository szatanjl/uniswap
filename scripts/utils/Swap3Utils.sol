// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { Script, console } from "std-ext/Script.sol";
import { IERC20, IUniswapV3Pool, SafeCast, SafeERC20, Swap3 } from "src/Swap3.sol";
import { ConfigUtils } from "./ConfigUtils.sol";

contract Swap3Utils is Script, ConfigUtils
{
	uint160 constant SWAP_RANGE = 79247967079631601766367806747;  // 0.05%

	function deploySwap3(uint256 admin) internal returns (Swap3)
	{
		vm.broadcast(admin);
		return new Swap3(_chain().factory);
	}

	function swap3(
		uint256 admin,
		uint256 sender,
		string memory recipientName,
		uint256 amount,
		string memory tokenInName,
		string memory tokenOutName,
		string memory poolName
	) internal
	{
		address tokenIn = address(token(tokenInName));
		address tokenOut = address(token(tokenOutName));
		require(
			tokenIn != tokenOut,
			"TokenIn must be different than TokenOut"
		);

		address pool_ = address(pool(poolName));
		address token0 = IUniswapV3Pool(pool_).token0();
		address token1 = IUniswapV3Pool(pool_).token1();
		require(
			(tokenIn == token0 && tokenOut == token1) ||
			(tokenIn == token1 && tokenOut == token0),
			string.concat(
				"Cannot swap ", tokenInName, " to ",
				tokenOutName, " using ", poolName
			)
		);

		address recipient = _recipient(recipientName, tokenOutName);
		address swap_ = _chain().swap;

		vm.broadcast(sender);
		SafeERC20.safeTransfer(IERC20(tokenIn), swap_, amount);

		vm.broadcast(admin);
		(int256 amount0, int256 amount1) =
			Swap3(swap_).swap(recipient, pool_, tokenOut, SWAP_RANGE);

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

		require(
			amount == SafeCast.toUint256(amount0),
			"Run out of liquidity"
		);
	}
}
