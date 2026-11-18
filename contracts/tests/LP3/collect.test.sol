// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.24;

import { LP3, LP3Test } from "./LP3Test.sol";

contract TestLP3 is LP3Test
{

function test_collect() public
{
	_setUp(1 << 96, 10);

	vm.prank(OPERATOR);
	LP.collect();

	vm.prank(ADMIN);
	LP.configureOperator(address(0));

	vm.prank(OPERATOR);
	vm.expectRevert(LP3.LP_UO.selector);
	LP.collect();

	vm.prank(address(0));
	vm.expectRevert(LP3.LP_UO.selector);
	LP.collect();

	vm.prank(ADMIN);
	LP.configureOperator(address(1));

	vm.prank(OPERATOR);
	vm.expectRevert(LP3.LP_UO.selector);
	LP.collect();

	vm.prank(address(1));
	LP.collect();
}

function testFuzz_collect(
	uint160 price,
	uint256 amount0,
	uint256 amount1,
	uint256 amount0_,
	uint256 amount1_
) public
{
	_setUp(price, amount0, amount1);

	vm.prank(OPERATOR);
	LP.collect();

	vm.expectRevert();
	LP.tryMint();

	(int24 lower, int24 upper) = LP.m_range();

	vm.assume(POOL.liquidity(lower) < POOL.maxLiquidityPerTick());
	vm.assume(POOL.liquidity(upper) < POOL.maxLiquidityPerTick());

	vm.prank(OPERATOR);
	LP.collect();

	vm.expectRevert();
	LP.tryMint();

	vm.assumeNoRevert();
	POOL.transfer(address(LP), amount0_, amount1_);

	vm.prank(OPERATOR);
	LP.collect();

	vm.expectRevert();
	LP.tryMint();

	bool shouldRevert =
		POOL.liquidity(lower) >= POOL.maxLiquidityPerTick() ||
		POOL.liquidity(upper) >= POOL.maxLiquidityPerTick();

	(uint256 amount0Before, uint256 amount1Before) = LP.balance();
	uint128 liquidityBefore = LP.liquidity();

	if (shouldRevert) {
		vm.expectRevert(abi.encodeWithSelector(
			LP3.LP_ML.selector,
			lower,
			upper
		));
	}
	vm.prank(OPERATOR);
	LP.collect();

	vm.expectRevert();
	LP.tryMint();

	(uint256 amount0After, uint256 amount1After) = LP.balance();
	assertEq(amount0After, amount0Before);
	assertEq(amount1After, amount1Before);
	assertEq(LP.liquidity(), liquidityBefore);

	_runSwaps();

	if (shouldRevert) {
		vm.expectRevert(abi.encodeWithSelector(
			LP3.LP_ML.selector,
			lower,
			upper
		));
	}
	vm.prank(OPERATOR);
	LP.collect();

	vm.expectRevert();
	LP.tryMint();

	assertGe(LP.liquidity(), liquidityBefore);

	if (LP.liquidity() <= liquidityBefore) {
		(amount0After, amount1After) = LP.balance();
		assertGe(amount0After, amount0Before);
		assertGe(amount1After, amount1Before);
	}
}

function testFuzzRevert_collect(address sender) public
{
	vm.assume(sender != ADMIN && sender != OPERATOR);

	vm.prank(sender);
	vm.expectRevert(LP3.LP_UO.selector);
	LP.collect();
}

}
