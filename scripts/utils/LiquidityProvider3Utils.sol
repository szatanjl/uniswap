// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { Script } from "std-ext/Script.sol";
import { LiquidityProvider3 } from "src/LiquidityProvider3.sol";
import { ConfigUtils } from "./ConfigUtils.sol";

contract LiquidityProvider3Utils is Script, ConfigUtils
{
	function deployLp3(
		uint256 admin,
		string memory token0Name,
		string memory token1Name,
		uint24 fee
	) internal returns (LiquidityProvider3)
	{
		address recipient = account("RECIPIENT");
		address token0 = address(token(token0Name));
		address token1 = address(token(token1Name));
		address pool = _pool(token0, token1, fee);

		vm.broadcast(admin);
		return new LiquidityProvider3(pool, recipient);
	}

	function withdraw3(
		uint256 recipient,
		string memory lpName,
		uint256 amount,
		string memory tokenName
	) internal
	{
		LiquidityProvider3 lp_ = lp(lpName);
		address token_ = address(token(tokenName));

		if (token_ == address(lp_.TOKEN0())) {
			vm.broadcast(recipient);
			require(lp_.withdraw0(amount), "Withdraw failed");
		} else if (token_ == address(lp_.TOKEN1())) {
			vm.broadcast(recipient);
			require(lp_.withdraw1(amount), "Withdraw failed");
		} else {
			revert("Invalid token");
		}
	}
}
