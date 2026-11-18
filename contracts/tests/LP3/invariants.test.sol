// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.24;

import { LP3Math, LP3Test, TickMath } from "./LP3Test.sol";

contract TestLP3 is LP3Test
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
	_assertState();

	(
		,,,
		uint256 amount0,
		uint256 amount1,
		uint128 liquidity,
		,,,
	) = LP.state();
	assertEq(amount0, 0);
	assertEq(amount1, 0);
	assertEq(liquidity, 0);

	assertEq(LP.ratelimitLength(), 3);
	{
		(uint256 range, uint256 count) = LP.RATELIMIT(0);
		assertEq(range, 365 days);
		assertEq(count, 400);
	}
	{
		(uint256 range, uint256 count) = LP.RATELIMIT(1);
		assertEq(range, 30 days);
		assertEq(count, 60);
	}
	{
		(uint256 range, uint256 count) = LP.RATELIMIT(2);
		assertEq(range, 1 days);
		assertEq(count, 10);
	}
}

function invariant() public view
{
	_assertConsts();
	_assertConfigurable();
	_assertVariables();
	_assertState();
}

function _assertConsts() public view
{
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

	uint256 len = LP.ratelimitLength();
	for (uint256 i = 1; i < len; i++) {
		(uint256 range, uint256 count) = LP.RATELIMIT(i);
		(uint256 rangePrev, uint256 countPrev) = LP.RATELIMIT(i - 1);
		assertLt(range, rangePrev);
		assertLt(count, countPrev);
	}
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

function _assertState() public view
{
	(
		,,,
		uint256 free0,
		uint256 free1,
		uint128 liquidity,
		uint256 locked0,
		uint256 locked1,
		,
	) = LP.state();

	(uint160 price,,,,,,) = LP.POOL().slot0();
	(uint160 lower, uint160 upper) = LP.m_prices();
	(uint256 amount0, uint256 amount1) =
		LP3Math.amounts(liquidity, price, lower, upper);

	assertEq(free0, LP.TOKEN0().balanceOf(address(LP)));
	assertEq(free1, LP.TOKEN1().balanceOf(address(LP)));
	assertEq(locked0, amount0);
	assertEq(locked1, amount1);
}

}
