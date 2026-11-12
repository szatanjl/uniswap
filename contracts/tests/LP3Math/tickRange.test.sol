// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { Test, stdError } from "std-ext/Test.sol";
import { LP3Math, TickMath } from "src/LP3Math.sol";

contract TestLP3Math is Test
{
	function test_tickRange() public pure
	{
		int24 lower = 0;
		int24 upper = 0;

		(lower, upper) = testFuzz_tickRange(0, 10, 953);
		assertEq(lower, -960);
		assertEq(upper, 960);

		(lower, upper) = testFuzz_tickRange(0, 10, 1397);
		assertEq(lower, -1400);
		assertEq(upper, 1400);

		(lower, upper) = testFuzz_tickRange(-887270, 10, 953);
		assertEq(lower, -887270);
		assertEq(upper, -886310);

		(lower, upper) = testFuzz_tickRange(-887270, 10, 1397);
		assertEq(lower, -887270);
		assertEq(upper, -885870);

		(lower, upper) = testFuzz_tickRange(887270, 10, 953);
		assertEq(lower, 886310);
		assertEq(upper, 887270);

		(lower, upper) = testFuzz_tickRange(887270, 10, 1397);
		assertEq(lower, 885870);
		assertEq(upper, 887270);

		(lower, upper) = testFuzz_tickRange(-887272, 10, 953);
		assertEq(lower, -887270);
		assertEq(upper, -886310);

		(lower, upper) = testFuzz_tickRange(-887272, 10, 1397);
		assertEq(lower, -887270);
		assertEq(upper, -885870);

		(lower, upper) = testFuzz_tickRange(887272, 10, 953);
		assertEq(lower, 886310);
		assertEq(upper, 887270);

		(lower, upper) = testFuzz_tickRange(887272, 10, 1397);
		assertEq(lower, 885870);
		assertEq(upper, 887270);
	}

	function testFuzz_tickRange(
		int24 tick,
		int24 spacing,
		int24 range
	) public pure returns (int24, int24)
	{
		vm.assume(spacing != 0);
		vm.assume(tick >= TickMath.MIN_TICK && tick <= TickMath.MAX_TICK);
		vm.assume(range >= 0 && range <= TickMath.MAX_TICK * 2 + 1);

		(int24 lower, int24 upper) = LP3Math.tickRange(tick, spacing, range);

		assertLe(lower, upper);
		assertGe(lower, TickMath.MIN_TICK);
		assertLe(upper, TickMath.MAX_TICK);
		assertEq(lower % spacing, 0);
		assertEq(upper % spacing, 0);

		if (tick >= TickMath.MIN_TICK / spacing * spacing) {
			assertLe(lower, tick);
		} else {
			assertEq(lower, TickMath.MIN_TICK / spacing * spacing);
		}
		if (tick <= TickMath.MAX_TICK / spacing * spacing) {
			assertGe(upper, tick);
		} else {
			assertEq(upper, TickMath.MAX_TICK / spacing * spacing);
		}

		if (tick < TickMath.MAX_TICK) {
			(int24 lower_, int24 upper_) =
				LP3Math.tickRange(tick + 1, spacing, range);
			assertGe(lower_, lower);
			assertGe(upper_, upper);
		}

		if (range < TickMath.MAX_TICK * 2 + 1) {
			(int24 lower_, int24 upper_) =
				LP3Math.tickRange(tick, spacing, range + 1);
			assertLe(lower_, lower);
			assertGe(upper_, upper);
		}

		return (lower, upper);
	}

	/// forge-config: default.allow_internal_expect_revert = true
	function testFuzzRevert_tickRange_tickTooSmall(
		int24 tick,
		int24 spacing,
		int24 range
	) public
	{
		vm.assume(spacing != 0);
		vm.assume(tick < TickMath.MIN_TICK);
		vm.assume(range >= 0 && range <= TickMath.MAX_TICK * 2 + 1);

		vm.expectRevert("LPM_TTL");
		LP3Math.tickRange(tick, spacing, range);
	}

	/// forge-config: default.allow_internal_expect_revert = true
	function testFuzzRevert_tickRange_tickTooLarge(
		int24 tick,
		int24 spacing,
		int24 range
	) public
	{
		vm.assume(spacing != 0);
		vm.assume(tick > TickMath.MAX_TICK);
		vm.assume(range >= 0 && range <= TickMath.MAX_TICK * 2 + 1);

		vm.expectRevert("LPM_TTU");
		LP3Math.tickRange(tick, spacing, range);
	}

	/// forge-config: default.allow_internal_expect_revert = true
	function testFuzzRevert_tickRange_spacing(
		int24 tick,
		int24 range
	) public
	{
		vm.assume(tick >= TickMath.MIN_TICK && tick <= TickMath.MAX_TICK);
		vm.assume(range >= 0 && range <= TickMath.MAX_TICK * 2 + 1);

		vm.expectRevert("LPM_TS");
		LP3Math.tickRange(tick, 0, range);
	}

	/// forge-config: default.allow_internal_expect_revert = true
	function testFuzzRevert_tickRange_rangeTooSmall(
		int24 tick,
		int24 spacing,
		int24 range
	) public
	{
		vm.assume(spacing != 0);
		vm.assume(tick >= TickMath.MIN_TICK && tick <= TickMath.MAX_TICK);
		vm.assume(range < 0);

		vm.expectRevert("LPM_TRL");
		LP3Math.tickRange(tick, spacing, range);
	}

	/// forge-config: default.allow_internal_expect_revert = true
	function testFuzzRevert_tickRange_rangeTooLarge(
		int24 tick,
		int24 spacing,
		int24 range
	) public
	{
		vm.assume(spacing != 0);
		vm.assume(tick >= TickMath.MIN_TICK && tick <= TickMath.MAX_TICK);
		vm.assume(range > TickMath.MAX_TICK * 2 + 1);

		vm.expectRevert("LPM_TRU");
		LP3Math.tickRange(tick, spacing, range);
	}

	function test_tickRound_floor() public pure
	{
		assertEq(testFuzz_tickRound(-10, 10, false), -10);
		assertEq(testFuzz_tickRound(-9, 10, false), -10);
		assertEq(testFuzz_tickRound(-1, 10, false), -10);
		assertEq(testFuzz_tickRound(0, 10, false), 0);
		assertEq(testFuzz_tickRound(1, 10, false), 0);
		assertEq(testFuzz_tickRound(9, 10, false), 0);
		assertEq(testFuzz_tickRound(10, 10, false), 10);

		assertEq(testFuzz_tickRound(TickMath.MIN_TICK + 10, 10, false), -887270);
		assertEq(testFuzz_tickRound(TickMath.MAX_TICK - 10, 10, false), 887260);

		assertEq(testFuzz_tickRound(TickMath.MIN_TICK, 10, false), -887270);
		assertEq(testFuzz_tickRound(TickMath.MAX_TICK, 10, false), 887270);

		assertEq(testFuzz_tickRound(type(int24).min, 10, false), -887270);
		assertEq(testFuzz_tickRound(type(int24).max, 10, false), 887270);

		assertEq(testFuzz_tickRound(TickMath.MIN_TICK, TickMath.MIN_TICK, false), -887272);
		assertEq(testFuzz_tickRound(-1, TickMath.MIN_TICK, false), -887272);
		assertEq(testFuzz_tickRound(0, TickMath.MIN_TICK, false), 0);
		assertEq(testFuzz_tickRound(1, TickMath.MIN_TICK, false), 0);
		assertEq(testFuzz_tickRound(TickMath.MAX_TICK, TickMath.MIN_TICK, false), 887272);

		assertEq(testFuzz_tickRound(TickMath.MIN_TICK, TickMath.MAX_TICK, false), -887272);
		assertEq(testFuzz_tickRound(-1, TickMath.MAX_TICK, false), -887272);
		assertEq(testFuzz_tickRound(0, TickMath.MAX_TICK, false), 0);
		assertEq(testFuzz_tickRound(1, TickMath.MAX_TICK, false), 0);
		assertEq(testFuzz_tickRound(TickMath.MAX_TICK, TickMath.MAX_TICK, false), 887272);

		assertEq(testFuzz_tickRound(TickMath.MIN_TICK, type(int24).min, false), 0);
		assertEq(testFuzz_tickRound(TickMath.MIN_TICK, type(int24).max, false), 0);

		assertEq(testFuzz_tickRound(TickMath.MAX_TICK, type(int24).min, false), 0);
		assertEq(testFuzz_tickRound(TickMath.MAX_TICK, type(int24).max, false), 0);
	}

	function test_tickRound_ceil() public pure
	{
		assertEq(testFuzz_tickRound(-10, 10, true), -10);
		assertEq(testFuzz_tickRound(-9, 10, true), 0);
		assertEq(testFuzz_tickRound(-1, 10, true), 0);
		assertEq(testFuzz_tickRound(0, 10, true), 0);
		assertEq(testFuzz_tickRound(1, 10, true), 10);
		assertEq(testFuzz_tickRound(9, 10, true), 10);
		assertEq(testFuzz_tickRound(10, 10, true), 10);

		assertEq(testFuzz_tickRound(TickMath.MIN_TICK + 10, 10, true), -887260);
		assertEq(testFuzz_tickRound(TickMath.MAX_TICK - 10, 10, true), 887270);

		assertEq(testFuzz_tickRound(TickMath.MIN_TICK, 10, true), -887270);
		assertEq(testFuzz_tickRound(TickMath.MAX_TICK, 10, true), 887270);

		assertEq(testFuzz_tickRound(type(int24).min, 10, true), -887270);
		assertEq(testFuzz_tickRound(type(int24).max, 10, true), 887270);

		assertEq(testFuzz_tickRound(TickMath.MIN_TICK, TickMath.MIN_TICK, false), -887272);
		assertEq(testFuzz_tickRound(-1, TickMath.MIN_TICK, true), 0);
		assertEq(testFuzz_tickRound(0, TickMath.MIN_TICK, true), 0);
		assertEq(testFuzz_tickRound(1, TickMath.MIN_TICK, true), 887272);
		assertEq(testFuzz_tickRound(TickMath.MAX_TICK, TickMath.MIN_TICK, false), 887272);

		assertEq(testFuzz_tickRound(TickMath.MIN_TICK, TickMath.MAX_TICK, false), -887272);
		assertEq(testFuzz_tickRound(-1, TickMath.MAX_TICK, true), 0);
		assertEq(testFuzz_tickRound(0, TickMath.MAX_TICK, true), 0);
		assertEq(testFuzz_tickRound(1, TickMath.MAX_TICK, true), 887272);
		assertEq(testFuzz_tickRound(TickMath.MAX_TICK, TickMath.MAX_TICK, false), 887272);

		assertEq(testFuzz_tickRound(TickMath.MIN_TICK, type(int24).min, true), 0);
		assertEq(testFuzz_tickRound(TickMath.MIN_TICK, type(int24).max, true), 0);

		assertEq(testFuzz_tickRound(TickMath.MAX_TICK, type(int24).min, true), 0);
		assertEq(testFuzz_tickRound(TickMath.MAX_TICK, type(int24).max, true), 0);
	}

	function testFuzz_tickRound(
		int24 tick,
		int24 spacing,
		bool ceil
	) public pure returns (int24)
	{
		vm.assume(spacing != 0);

		int24 shift = ceil ? TickMath.MAX_TICK : TickMath.MIN_TICK;
		int24 tick_ = LP3Math._tickRound(tick, spacing, shift);
		assertGe(tick_, TickMath.MIN_TICK);
		assertLe(tick_, TickMath.MAX_TICK);
		assertEq(tick_ % spacing, 0);

		int24 spacing_ =
			spacing < TickMath.MIN_TICK ? -TickMath.MIN_TICK :
			spacing > TickMath.MAX_TICK ? TickMath.MAX_TICK :
			spacing < 0 ? -spacing : spacing;

		if (spacing < TickMath.MIN_TICK || spacing > TickMath.MAX_TICK) {
			assertEq(tick_, 0);
		} else if (tick >= TickMath.MIN_TICK && tick <= TickMath.MAX_TICK) {
			assertGt(tick_, tick - spacing_);
			assertLt(tick_, tick + spacing_);
		}

		if (tick < type(int24).max) {
			int24 tick1 = LP3Math._tickRound(tick + 1, spacing, shift);
			assertGe(tick1, tick_);
		}

		int24 tickFloor = LP3Math._tickRound(tick, spacing, TickMath.MIN_TICK);
		int24 tickCeil = LP3Math._tickRound(tick, spacing, TickMath.MAX_TICK);
		assert(tickFloor == tickCeil || tickFloor + spacing_ == tickCeil);

		return tick_;
	}

	/// forge-config: default.allow_internal_expect_revert = true
	function testFuzzRevert_tickRound(int24 tick, bool ceil) public
	{
		int24 shift = ceil ? TickMath.MAX_TICK : TickMath.MIN_TICK;

		vm.expectRevert(stdError.divisionError);
		LP3Math._tickRound(tick, 0, shift);
	}
}
