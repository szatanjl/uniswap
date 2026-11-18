// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.24;

import { LP3, LP3Test, Math, TickMath } from "./LP3Test.sol";

contract TestLP3 is LP3Test
{

function testFuzz_kill_none(
	uint160 price,
	uint256 amount0,
	uint256 amount1
) public
{
	_setUp(price, amount0, amount1);

	vm.prank(OPERATOR);
	LP.kill(type(uint256).max, false, 0);

	(uint256 amount0_, uint256 amount1_) = LP.balance();
	assertEq(amount0_, amount0);
	assertEq(amount1_, amount1);
	assertEq(LP.liquidity(), 0);

	_runSwaps();

	vm.prank(OPERATOR);
	vm.expectRevert(LP3.LP_UO.selector);
	LP.kill(type(uint256).max, false, 0);

	vm.prank(ADMIN);
	LP.kill(type(uint256).max, false, 0);

	(amount0_, amount1_) = LP.balance();
	assertEq(amount0_, amount0);
	assertEq(amount1_, amount1);
	assertEq(LP.liquidity(), 0);
}

function testFuzz_kill_some(
	uint160 price,
	uint128 amount0,
	uint128 amount1
) public
{
	_setUp(price, amount0, amount1);
	LP.mint();

	vm.prank(OPERATOR);
	LP.kill(type(uint256).max, false, 0);

	(uint256 amount0_, uint256 amount1_) = LP.balance();
	assertApproxEqAbs(amount0_, amount0, 1);
	assertApproxEqAbs(amount1_, amount1, 1);
	assertEq(LP.liquidity(), 0);
}

function testFuzz_kill_swap0(
	uint160 price,
	uint128 amount0,
	uint128 amount1
) public
{
	_setUp(price, amount0, amount1);

	uint256 seed = price ^ amount0 ^ amount1;
	if (seed % 3 != 0) {
		LP.mint();
	}

	vm.prank(OPERATOR);
	try LP.kill(type(uint256).max, false, TickMath.MAX_SQRT_RATIO - 1) {
		(uint256 amount0_, uint256 amount1_) = LP.balance();
		assertGe(amount0_ + 1, amount0);
		assertEq(amount1_, 0);
	} catch {
		vm.prank(OPERATOR);
		LP.kill(type(uint256).max, false, 0);
		(uint256 amount0_, uint256 amount1_) = LP.balance();
		assertApproxEqAbs(amount0_, amount0, 1);
		assertApproxEqAbs(amount1_, amount1, 1);
	}
}

function testFuzz_kill_swap1(
	uint160 price,
	uint128 amount0,
	uint128 amount1
) public
{
	_setUp(price, amount0, amount1);

	uint256 seed = price ^ amount0 ^ amount1;
	if (seed % 3 != 0) {
		LP.mint();
	}

	vm.prank(OPERATOR);
	try LP.kill(type(uint256).max, true, TickMath.MIN_SQRT_RATIO + 1) {
		(uint256 amount0_, uint256 amount1_) = LP.balance();
		assertEq(amount0_, 0);
		assertGe(amount1_ + 1, amount1);
	} catch {
		vm.prank(OPERATOR);
		LP.kill(type(uint256).max, true, 0);
		(uint256 amount0_, uint256 amount1_) = LP.balance();
		assertApproxEqAbs(amount0_, amount0, 1);
		assertApproxEqAbs(amount1_, amount1, 1);
	}
}

function testFuzz_kill_outsideLowerRange(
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

	vm.prank(OPERATOR);
	try LP.kill(type(uint256).max, false, 0) {
	} catch (bytes memory err) {
		// forge-lint: disable-next-item(unsafe-typecast)
		vm.assume(bytes4(err) != LP3.LP_BA.selector);
		fail("LP.kill() reverted");
	}

	(uint256 amount0After, uint256 amount1After) = LP.balance();
	assertGe(amount0After, amount0Before);
	assertEq(amount1After, amount1Before);
	assertEq(LP.liquidity(), 0);
}

function testFuzz_kill_outsideUpperRange(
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

	vm.prank(OPERATOR);
	try LP.kill(type(uint256).max, false, 0) {
	} catch (bytes memory err) {
		// forge-lint: disable-next-item(unsafe-typecast)
		vm.assume(bytes4(err) != LP3.LP_BA.selector);
		fail("LP.kill() reverted");
	}

	(uint256 amount0After, uint256 amount1After) = LP.balance();
	assertEq(amount0After, amount0Before);
	assertGe(amount1After, amount1Before);
	assertEq(LP.liquidity(), 0);
}

function testFuzzRevert_kill(
	address sender,
	bool zeroForOne,
	uint160 price
) public
{
	vm.assume(sender != ADMIN && sender != OPERATOR);

	vm.prank(sender);
	vm.expectRevert(LP3.LP_UO.selector);
	LP.kill(type(uint256).max, zeroForOne, price);
}

}
