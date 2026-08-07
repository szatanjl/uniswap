// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { LP3Test, LiquidityProvider3, Math, SafeCast } from "./LP3Test.sol";

contract TestLiquidityProvider3 is LP3Test
{
	function testFuzz_mint(
		uint160 price,
		uint256 amount0,
		uint256 amount1,
		uint256 amount0_,
		uint256 amount1_
	) public
	{
		_setUp(price, amount0, amount1);

		LP.mint();

		vm.expectRevert();
		LP.tryMint();

		(int24 lower, int24 upper) = LP.m_range();
		vm.assume(POOL.liquidity(lower) < POOL.maxLiquidityPerTick());
		vm.assume(POOL.liquidity(upper) < POOL.maxLiquidityPerTick());

		LP.mint();

		vm.expectRevert();
		LP.tryMint();

		vm.assumeNoRevert();
		POOL.transfer(address(LP), amount0_, amount1_);

		LP.mint();

		vm.expectRevert();
		LP.tryMint();
	}

	function testFuzzRevert_mint(uint160 price) public
	{
		_setUp(price, 0, 0);

		(int24 lower, int24 upper) = LP.m_range();
		uint128 max = POOL.maxLiquidityPerTick() - SafeCast.toUint128(
			Math.max(POOL.liquidity(lower), POOL.liquidity(upper))
		);
		POOL.mint(lower, upper, max);

		vm.expectRevert(abi.encodeWithSelector(
			LiquidityProvider3.LP_ML.selector,
			lower,
			upper
		));
		LP.mint();
	}

	function testFuzz_uniswapV3MintCallback(
		uint160 price,
		uint256 amount0,
		uint256 amount1,
		uint256 withdrawAmount0,
		uint256 withdrawAmount1
	) public
	{
		vm.assume(withdrawAmount0 <= amount0);
		vm.assume(withdrawAmount1 <= amount1);

		_setUp(price, amount0, amount1);

		(uint256 poolAmount0, uint256 poolAmount1) = POOL.balance();

		vm.prank(address(LP.POOL()));
		LP.uniswapV3MintCallback(withdrawAmount0, withdrawAmount1, "");

		(uint256 amount0_, uint256 amount1_) = LP.balance();
		assertEq(amount0_, amount0 - withdrawAmount0);
		assertEq(amount1_, amount1 - withdrawAmount1);

		(uint256 poolAmount0_, uint256 poolAmount1_) = POOL.balance();
		assertEq(poolAmount0_, poolAmount0 + withdrawAmount0);
		assertEq(poolAmount1_, poolAmount1 + withdrawAmount1);
	}

	function testFuzzRevert_uniswapV3MintCallback_permissions(
		address caller
	) public
	{
		vm.assume(caller != address(LP.POOL()));

		vm.prank(caller);
		vm.expectRevert(abi.encodeWithSelector(
			LiquidityProvider3.LP_MP.selector,
			caller
		));
		LP.uniswapV3MintCallback(10, 25000, "");
	}

	function testFuzzRevert_uniswapV3MintCallback_transfers(
		uint256 amount0,
		uint256 amount1,
		uint256 withdrawAmount0,
		uint256 withdrawAmount1
	) public
	{
		vm.assume(withdrawAmount0 > amount0 || withdrawAmount1 > amount1);

		POOL.transfer(address(LP), amount0, amount1);

		vm.prank(address(LP.POOL()));
		if (withdrawAmount0 > amount0) {
			vm.expectRevert(abi.encodeWithSelector(
				LiquidityProvider3.LP_M0.selector,
				withdrawAmount0,
				withdrawAmount1
			));
		} else {
			vm.expectRevert(abi.encodeWithSelector(
				LiquidityProvider3.LP_M1.selector,
				withdrawAmount0,
				withdrawAmount1
			));
		}
		LP.uniswapV3MintCallback(withdrawAmount0, withdrawAmount1, "");
	}
}
