// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.27;

import { LP3, LP3Math, LP3Test, Math, TickMath } from "./LP3Test.sol";

contract TestLP3 is LP3Test
{

function testFuzz_burn_none(
	uint160 price,
	uint256 amount0,
	uint256 amount1,
	uint256 liquidity
) public
{
	_setUp(price, amount0, amount1);

	LP.burn(liquidity);

	(uint256 amount0_, uint256 amount1_) = LP.balance();
	assertEq(amount0_, amount0);
	assertEq(amount1_, amount1);
	assertEq(LP.liquidity(), 0);

	_runSwaps();
	LP.burn(liquidity);

	(amount0_, amount1_) = LP.balance();
	assertEq(amount0_, amount0);
	assertEq(amount1_, amount1);
	assertEq(LP.liquidity(), 0);
}

function testFuzz_burn_zero(
	uint160 price,
	uint256 amount0,
	uint256 amount1
) public
{
	_setUp(price, amount0, amount1);
	LP.mint();
	(uint256 amount0Before, uint256 amount1Before) = LP.balance();
	uint128 liquidityBefore = LP.liquidity();

	LP.burn(0);

	(uint256 amount0After, uint256 amount1After) = LP.balance();
	assertEq(amount0After, amount0Before);
	assertEq(amount1After, amount1Before);
	assertEq(LP.liquidity(), liquidityBefore);

	_runSwaps();
	LP.burn(0);

	(amount0After, amount1After) = LP.balance();
	assertGe(amount0After, amount0Before);
	assertGe(amount1After, amount1Before);
	assertEq(LP.liquidity(), liquidityBefore);
}

function testFuzz_burn_some(
	uint160 price,
	uint128 amount0,
	uint128 amount1,
	uint128 liquidity
) public
{
	_setUp(price, amount0, amount1);
	LP.mint();
	vm.assume(liquidity <= LP.liquidity());
	(uint256 amount0Before, uint256 amount1Before) = LP.balance();
	uint128 liquidityBefore = LP.liquidity();

	(uint160 lower, uint160 upper) = LP.m_prices();
	(uint256 amount0Locked, uint256 amount1Locked) =
		LP3Math.amounts(liquidity, price, lower, upper);

	LP.burn(liquidity);

	(uint256 amount0After, uint256 amount1After) = LP.balance();
	assertEq(amount0After, amount0Before + amount0Locked);
	assertEq(amount1After, amount1Before + amount1Locked);
	assertEq(LP.liquidity(), liquidityBefore - liquidity);
}

function testFuzz_burn_all(
	uint160 price,
	uint128 amount0,
	uint128 amount1
) public
{
	_setUp(price, amount0, amount1);
	LP.mint();

	LP.burn(type(uint256).max);

	(uint256 amount0_, uint256 amount1_) = LP.balance();
	assertApproxEqAbs(amount0_, amount0, 1);
	assertApproxEqAbs(amount1_, amount1, 1);
	assertEq(LP.liquidity(), 0);
}

function testFuzz_burn_outsideLowerRange(
	uint160 price,
	uint128 amount0,
	uint128 amount1
) public
{
	vm.assume(price > TickMath.MIN_SQRT_RATIO + 1);

	_setUp(price, amount0, amount1);
	LP.mint();
	(uint256 amount0Before, uint256 amount1Before) = LP.balance();

	(uint256 amount_,) = POOL.reserves();
	// Casts are safe because int256.max fits in uint256,
	// and min(uint256, int256.max) fits in int256
	// forge-lint: disable-next-item(unsafe-typecast)
	int256 amount = int256(Math.min(amount_, uint256(type(int256).max)));
	POOL.swap(true, amount, TickMath.MIN_SQRT_RATIO + 1);

	(uint160 lower,) = LP.m_prices();
	vm.assume(POOL.price() < lower);

	try LP.burn(type(uint256).max) {
	} catch (bytes memory err) {
		// forge-lint: disable-next-item(unsafe-typecast)
		vm.assume(bytes4(err) != LP3.LP_BA.selector);
		fail("LP.burn() reverted");
	}

	(uint256 amount0After, uint256 amount1After) = LP.balance();
	assertGe(amount0After, amount0Before);
	assertEq(amount1After, amount1Before);
	assertEq(LP.liquidity(), 0);
}

function testFuzz_burn_outsideUpperRange(
	uint160 price,
	uint128 amount0,
	uint128 amount1
) public
{
	vm.assume(price < TickMath.MAX_SQRT_RATIO - 1);

	_setUp(price, amount0, amount1);
	LP.mint();
	(uint256 amount0Before, uint256 amount1Before) = LP.balance();

	(,uint256 amount_) = POOL.reserves();
	// Casts are safe because int256.max fits in uint256,
	// and min(uint256, int256.max) fits in int256
	// forge-lint: disable-next-item(unsafe-typecast)
	int256 amount = int256(Math.min(amount_, uint256(type(int256).max)));
	POOL.swap(false, amount, TickMath.MAX_SQRT_RATIO - 1);

	(,uint160 upper) = LP.m_prices();
	vm.assume(POOL.price() > upper);

	try LP.burn(type(uint256).max) {
	} catch (bytes memory err) {
		// forge-lint: disable-next-item(unsafe-typecast)
		vm.assume(bytes4(err) != LP3.LP_BA.selector);
		fail("LP.burn() reverted");
	}

	(uint256 amount0After, uint256 amount1After) = LP.balance();
	assertEq(amount0After, amount0Before);
	assertGe(amount1After, amount1Before);
	assertEq(LP.liquidity(), 0);
}

function testFuzzRevert_burn(
	uint160 price,
	uint256 amount0,
	uint256 amount1
) public
{
	_setUp(price, amount0, amount1);
	LP.mint();

	(uint256 amount0_, uint256 amount1_) = LP.balance();
	if (
		amount0 - amount0_ > type(uint128).max ||
		amount1 - amount1_ > type(uint128).max
	) {
		vm.expectPartialRevert(LP3.LP_BA.selector);
	}
	LP.burn(type(uint256).max);
}

}
