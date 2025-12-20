// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.30;

import { LPTest, TickMath } from "./LPTest.sol";

contract TestLiquidityProvider is LPTest
{
	function test_constructor() public
	{
		testFuzz_constructor(1 << 96, 1);
		testFuzz_constructor(1 << 96, 10);
		testFuzz_constructor(1 << 96, 60);

		testFuzz_constructor(TickMath.MIN_SQRT_RATIO, 1);
		testFuzz_constructor(4295558252, 10);
		testFuzz_constructor(4306310044, 60);

		testFuzz_constructor(TickMath.MAX_SQRT_RATIO - 1, 1);
		testFuzz_constructor(1461300573427867316570072651998408279850435624081, 10);
		testFuzz_constructor(1457652066949847389969617340386294118487833376468, 60);
	}

	function testFuzz_constructor(uint160 price, int24 spacing) public
	{
		if (spacing != 1 && spacing != 10 && spacing != 60) {
			spacing = int8(spacing % 3 == 0 ? 1 : spacing % 3 == 1 ? 10 : 60);
		}

		_setUp(price, spacing);

		_assertConsts();
		_assertConfigurable();
		_assertVariables();
	}

	function invariant() public view
	{
		_assertConsts();
		_assertConfigurable();
		_assertVariables();
	}

	function _assertConsts() public view
	{
		assertEq(LP.RECIPIENT(), RECIPIENT);
		assertEq(LP.ADMIN(), ADMIN);
		assertEq(address(LP.POOL()), address(POOL.POOL()));
		assertEq(address(LP.TOKEN0()), address(POOL.TOKEN0()));
		assertEq(address(LP.TOKEN1()), address(POOL.TOKEN1()));
	}

	function _assertConfigurable() public view
	{
		assertGe(LP.SWAP_RANGE(), 1 << 96);
		assertGe(LP.MINT_RANGE(), LP.MINT_THRESHOLD());
		assertGt(LP.MINT_THRESHOLD(), 1);
	}

	function _assertVariables() public view
	{
		int24 spacing = LP.POOL().tickSpacing();
		(uint160 plower, uint160 pupper) = LP.m_prices();
		(int24 rlower, int24 rupper) = LP.m_range();
		(int24 tlower, int24 tupper) = LP.m_threshold();

		assertEq(plower, TickMath.getSqrtRatioAtTick(rlower));
		assertEq(pupper, TickMath.getSqrtRatioAtTick(rupper));

		assertLe(rlower, rupper);
		assertGe(rlower, TickMath.MIN_TICK);
		assertLe(rupper, TickMath.MAX_TICK);
		assertEq(rlower % spacing, 0);
		assertEq(rupper % spacing, 0);

		assertLe(tlower, tlower);
		assertGe(tlower, TickMath.MIN_TICK);
		assertLe(tupper, TickMath.MAX_TICK);
		assertEq(tlower % spacing, 0);
		assertEq(tupper % spacing, 0);

		assertLe(rlower, tlower);
		assertGe(rupper, tupper);
	}
}
