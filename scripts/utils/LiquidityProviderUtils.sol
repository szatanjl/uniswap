// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { Script } from "std-ext/Script.sol";
import { LiquidityProvider } from "src/LiquidityProvider.sol";
import { ConfigUtils } from "./ConfigUtils.sol";

contract LiquidityProviderUtils is Script, ConfigUtils
{
	function deployLp(
		uint256 admin,
		string memory poolName
	) internal returns (LiquidityProvider)
	{
		address recipient = account("RECIPIENT");
		address pool_ = address(pool(poolName));

		vm.broadcast(admin);
		return new LiquidityProvider(pool_, recipient);
	}

	function withdraw(
		uint256 recipient,
		string memory lpName,
		uint256 amount,
		string memory tokenName
	) internal
	{
		LiquidityProvider lp_ = lp(lpName);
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
