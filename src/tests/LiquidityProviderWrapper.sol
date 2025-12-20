// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.30;

import { LiquidityProvider } from "src/LiquidityProvider.sol";

contract LiquidityProviderWrapper is LiquidityProvider
{
	constructor(address pool, address recipient)
		LiquidityProvider(pool, recipient)
	{}

	function recalculateTicks() public
	{
		_recalculateTicks();
	}
}
