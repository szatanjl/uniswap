// SPDX-License-Identifier: UNLICENSED
pragma solidity =0.7.6;

import { TickMath } from "uniswap3/contracts/libraries/TickMath.sol";
import { ITickMathOrig } from "./ITickMathOrig.sol";

contract TickMathOrig is ITickMathOrig
{
	/// forge-lint: disable-start(mixed-case-function)

	function MIN_TICK() public override pure returns (int24)
	{
		return TickMath.MIN_TICK;
	}

	function MAX_TICK() public override pure returns (int24)
	{
		return TickMath.MAX_TICK;
	}

	function MIN_SQRT_RATIO() public override pure returns (uint160)
	{
		return TickMath.MIN_SQRT_RATIO;
	}

	function MAX_SQRT_RATIO() public override pure returns (uint160)
	{
		return TickMath.MAX_SQRT_RATIO;
	}

	/// forge-lint: disable-end(mixed-case-function)

	function getSqrtRatioAtTick(int24 tick) public override pure returns (uint160)
	{
		return TickMath.getSqrtRatioAtTick(tick);
	}

	function getTickAtSqrtRatio(uint160 ratio) public override pure returns (int24)
	{
		return TickMath.getTickAtSqrtRatio(ratio);
	}
}
