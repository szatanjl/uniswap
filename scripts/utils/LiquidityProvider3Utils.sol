// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { LP3Math, Math } from "src/LP3Math.sol";
import { Script } from "std-ext/Script.sol";
import { LiquidityProvider3 } from "src/LiquidityProvider3.sol";
import { ConfigUtils } from "./ConfigUtils.sol";

contract LiquidityProvider3Utils is Script, ConfigUtils
{
	function lp3deploy(
		uint256 admin,
		string memory token0Name,
		string memory token1Name,
		uint24 fee
	) internal returns (LiquidityProvider3)
	{
		address token0 = address(token(token0Name));
		address token1 = address(token(token1Name));
		address pool = _pool(token0, token1, fee);

		vm.broadcast(admin);
		return new LiquidityProvider3(pool);
	}

	function lp3withdraw(
		uint256 admin,
		string memory lpName,
		uint256 amount,
		string memory tokenName,
		uint256 limit
	) internal
	{
		// Cast is safe because min(uint256, uint64.max) fits in uint64
		uint64 ratio = uint64(Math.min(limit / 1e12, type(uint64).max));
		uint160 range = LP3Math.sqrtRatio(ratio);

		LiquidityProvider3 lp_ = lp(lpName);
		(uint160 price,,,,,,) = lp_.POOL().slot0();
		address token_ = address(token(tokenName));

		if (token_ == address(lp_.TOKEN0())) {
			uint160 priceLimit = LP3Math.priceLimit0(price, range);
			vm.broadcast(admin);
			lp_.withdraw0(amount, priceLimit);
		} else if (token_ == address(lp_.TOKEN1())) {
			uint160 priceLimit = LP3Math.priceLimit1(price, range);
			vm.broadcast(admin);
			lp_.withdraw1(amount, priceLimit);
		} else {
			revert("Invalid token");
		}
	}

	function lp3withdraw(
		uint256 admin,
		string memory lpName,
		uint256 amount,
		string memory tokenName
	) internal
	{
		return lp3withdraw(admin, lpName, amount, tokenName, 0.0005 ether);
	}
}
