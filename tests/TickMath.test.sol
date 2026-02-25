// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.33;

import { Test } from "std-ext/Test.sol";
import { TickMath } from "src/TickMath.sol";
import { ITickMathOrig } from "tests/helpers/ITickMathOrig.sol";

contract TestTickMath is Test
{
	ITickMathOrig immutable ORIG = ITickMathOrig(deployCode("TickMathOrig.sol"));

	function test_consts() public view
	{
		assertEq(TickMath.MIN_TICK, ORIG.MIN_TICK());
		assertEq(TickMath.MAX_TICK, ORIG.MAX_TICK());
		assertEq(TickMath.MIN_SQRT_RATIO, ORIG.MIN_SQRT_RATIO());
		assertEq(TickMath.MAX_SQRT_RATIO, ORIG.MAX_SQRT_RATIO());
	}

	function test_getSqrtRatioAtTick() public
	{
		vm.skip(true);

		vm.pauseGasMetering();

		for (int24 tick = TickMath.MIN_TICK; tick <= TickMath.MAX_TICK; tick++) {
			uint160 ratio = TickMath.getSqrtRatioAtTick(tick);
			uint160 ratioOrig = ORIG.getSqrtRatioAtTick(tick);
			assertEq(ratio, ratioOrig);
		}
	}

	function testFuzz_getTickAtSqrtRatio(uint160 ratio) public view
	{
		vm.assume(ratio >= TickMath.MIN_SQRT_RATIO);
		vm.assume(ratio < TickMath.MAX_SQRT_RATIO);

		int24 tick = TickMath.getTickAtSqrtRatio(ratio);
		int24 tickOrig = ORIG.getTickAtSqrtRatio(ratio);
		assertEq(tick, tickOrig);
	}
}
