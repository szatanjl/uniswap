// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { LP3Test, TickMath } from "./LP3Test.sol";

contract TestLiquidityProvider3 is LP3Test
{
	function test_recalculateTicks_zero1() public
	{
		_setUp(TickMath.getSqrtRatioAtTick(0), 1);

		LP.recalculateTicks();

		(uint160 plower, uint160 pupper) = LP.m_prices();
		(int24 rlower, int24 rupper) = LP.m_range();
		(int24 tlower, int24 tupper) = LP.m_threshold();

		assertEq(plower, 73883188718652542873683114569);
		assertEq(pupper, 84959810807434252634119404139);
		assertEq(rlower, -1397);
		assertEq(rupper, 1397);
		assertEq(tlower, -953);
		assertEq(tupper, 953);
	}

	function test_recalculateTicks_min1() public
	{
		_setUp(TickMath.getSqrtRatioAtTick(-887272), 1);

		LP.recalculateTicks();

		(uint160 plower, uint160 pupper) = LP.m_prices();
		(int24 rlower, int24 rupper) = LP.m_range();
		(int24 tlower, int24 tupper) = LP.m_threshold();

		assertEq(plower, 4295128739);
		assertEq(pupper, 4605853695);
		assertEq(rlower, -887272);
		assertEq(rupper, -885875);
		assertEq(tlower, -887272);
		assertEq(tupper, -886319);
	}

	function test_recalculateTicks_max1() public
	{
		_setUp(TickMath.getSqrtRatioAtTick(887272) - 1, 1);

		LP.recalculateTicks();

		(uint160 plower, uint160 pupper) = LP.m_prices();
		(int24 rlower, int24 rupper) = LP.m_range();
		(int24 tlower, int24 tupper) = LP.m_threshold();

		assertEq(plower, 1362784908259849539932849371252580756780402079353);
		assertEq(pupper, 1461446703485210103287273052203988822378723970342);
		assertEq(rlower, 885874);
		assertEq(rupper, 887272);
		assertEq(tlower, 886318);
		assertEq(tupper, 887272);
	}

	function test_recalculateTicks_zero10() public
	{
		_setUp(TickMath.getSqrtRatioAtTick(0), 10);

		LP.recalculateTicks();

		(uint160 plower, uint160 pupper) = LP.m_prices();
		(int24 rlower, int24 rupper) = LP.m_range();
		(int24 tlower, int24 tupper) = LP.m_threshold();

		assertEq(plower, 73872107625492932171856337918);
		assertEq(pupper, 84972555097649348510832105720);
		assertEq(rlower, -1400);
		assertEq(rupper, 1400);
		assertEq(tlower, -960);
		assertEq(tupper, 960);
	}

	function test_recalculateTicks_min10() public
	{
		_setUp(TickMath.getSqrtRatioAtTick(-887270), 10);

		LP.recalculateTicks();

		(uint160 plower, uint160 pupper) = LP.m_prices();
		(int24 rlower, int24 rupper) = LP.m_range();
		(int24 tlower, int24 tupper) = LP.m_threshold();

		assertEq(plower, 4295558252);
		assertEq(pupper, 4607005244);
		assertEq(rlower, -887270);
		assertEq(rupper, -885870);
		assertEq(tlower, -887270);
		assertEq(tupper, -886310);
	}

	function test_recalculateTicks_max10() public
	{
		_setUp(TickMath.getSqrtRatioAtTick(887270), 10);

		LP.recalculateTicks();

		(uint160 plower, uint160 pupper) = LP.m_prices();
		(int24 rlower, int24 rupper) = LP.m_range();
		(int24 tlower, int24 tupper) = LP.m_threshold();

		assertEq(plower, 1362512392156294359480221815626489210734015643721);
		assertEq(pupper, 1461300573427867316570072651998408279850435624081);
		assertEq(rlower, 885870);
		assertEq(rupper, 887270);
		assertEq(tlower, 886310);
		assertEq(tupper, 887270);
	}

	function test_recalculateTicks_zero60() public
	{
		_setUp(TickMath.getSqrtRatioAtTick(0), 60);

		LP.recalculateTicks();

		(uint160 plower, uint160 pupper) = LP.m_prices();
		(int24 rlower, int24 rupper) = LP.m_range();
		(int24 tlower, int24 tupper) = LP.m_threshold();

		assertEq(plower, 73724518427970296465190712040);
		assertEq(pupper, 85142661752609227933320146313);
		assertEq(rlower, -1440);
		assertEq(rupper, 1440);
		assertEq(tlower, -960);
		assertEq(tupper, 960);
	}

	function test_recalculateTicks_min60() public
	{
		_setUp(TickMath.getSqrtRatioAtTick(-887220), 60);

		LP.recalculateTicks();

		(uint160 plower, uint160 pupper) = LP.m_prices();
		(int24 rlower, int24 rupper) = LP.m_range();
		(int24 tlower, int24 tupper) = LP.m_threshold();

		assertEq(plower, 4306310044);
		assertEq(pupper, 4627782443);
		assertEq(rlower, -887220);
		assertEq(rupper, -885780);
		assertEq(tlower, -887220);
		assertEq(tupper, -886260);
	}

	function test_recalculateTicks_max60() public
	{
		_setUp(TickMath.getSqrtRatioAtTick(887220), 60);

		LP.recalculateTicks();

		(uint160 plower, uint160 pupper) = LP.m_prices();
		(int24 rlower, int24 rupper) = LP.m_range();
		(int24 tlower, int24 tupper) = LP.m_threshold();

		assertEq(plower, 1356395166328197219937122638338552106703750495454);
		assertEq(pupper, 1457652066949847389969617340386294118487833376468);
		assertEq(rlower, 885780);
		assertEq(rupper, 887220);
		assertEq(tlower, 886260);
		assertEq(tupper, 887220);
	}

	function testFuzz_recalculateTicks(
		uint160 price,
		uint64 range,
		uint64 threshold
	) public
	{
		uint256 seed = price ^ range ^ threshold;
		int24 spacing = int8(seed % 3 == 0 ? 1 : seed % 3 == 1 ? 10 : 60);
		int24 maxTick = TickMath.MAX_TICK / spacing * spacing;

		_setUp(price, spacing);

		vm.prank(ADMIN);
		vm.assumeNoRevert();
		LP.configureMint(range, threshold);
		LP.recalculateTicks();

		int24 tick = TickMath.getTickAtSqrtRatio(price);
		(uint160 plower, uint160 pupper) = LP.m_prices();
		(int24 rlower, int24 rupper) = LP.m_range();
		(int24 tlower, int24 tupper) = LP.m_threshold();

		assertLe(plower, pupper);
		assertLe(plower, price);
		if (tick < maxTick) {
			assertGe(pupper, price);
		} else {
			assertEq(pupper, TickMath.getSqrtRatioAtTick(maxTick));
		}
		assertGe(plower, TickMath.MIN_SQRT_RATIO);
		assertLe(pupper, TickMath.MAX_SQRT_RATIO);
		assertEq(plower, TickMath.getSqrtRatioAtTick(rlower));
		assertEq(pupper, TickMath.getSqrtRatioAtTick(rupper));

		assertLe(rlower, rupper);
		assertLe(rlower, tick);
		assertGe(rupper, tick);
		assertGe(rlower, TickMath.MIN_TICK);
		assertLe(rupper, TickMath.MAX_TICK);
		assertEq(rlower % spacing, 0);
		assertEq(rupper % spacing, 0);

		assertLe(tlower, tupper);
		assertLe(tlower, tick);
		assertGe(tupper, tick);
		assertGe(tlower, TickMath.MIN_TICK);
		assertLe(tupper, TickMath.MAX_TICK);
		assertEq(tlower % spacing, 0);
		assertEq(tupper % spacing, 0);

		assertLe(rlower, tlower);
		assertGe(rupper, tupper);
	}
}
