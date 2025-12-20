// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.30;

import { Test } from "testing/Test.sol";
import { LPMath, TickMath } from "src/LPMath.sol";

contract TestLPMath is Test
{
	function test_amounts() public pure
	{
		uint256 liquidity = type(uint128).max;
		uint160 one = 1 << 96;
		uint160 max = type(uint160).max;

		uint256 amount0 = 0;
		uint256 amount1 = 0;

		(amount0, amount1) = testFuzz_amounts(liquidity, one, one >> 1, one << 1);
		assertEq(amount0, liquidity / 2);
		assertEq(amount1, liquidity / 2);

		(amount0, amount1) = testFuzz_amounts(liquidity, one, one >> 2, one << 2);
		assertEq(amount0, liquidity * 3 / 4);
		assertEq(amount1, liquidity * 3 / 4);

		(amount0, amount1) = testFuzz_amounts(liquidity, 1, 1, max);
		assertEq(amount0, 26959946667150639794667015087019630673557916260007861399436356747264);
		assertEq(amount1, 0);

		(amount0, amount1) = testFuzz_amounts(liquidity, one, 1, max);
		assertEq(amount0, 340282366920938463444927863358058659839);
		assertEq(amount1, 340282366920938463463374607427473244159);

		(amount0, amount1) = testFuzz_amounts(liquidity, max, 1, max);
		assertEq(amount0, 0);
		assertEq(amount1, 6277101735386680763835789423207666416083908700381735026688);

		(amount0, amount1) = testFuzz_amounts(
			type(uint256).max,
			one,
			TickMath.MIN_SQRT_RATIO,
			TickMath.MAX_SQRT_RATIO
		);
		assertEq(amount0, 115792089237316195417293647325361895805913388085650857124123123122429361649060);
		assertEq(amount1, 115792089237316195417293647324092391476474371684942449408475686250731559452671);

		(amount0, amount1) = testFuzz_amounts(type(uint256).max, one, 1, max);
		assertEq(amount0, 115792089237316195417293883273301227089434195242432897623355228563444800159743);
		assertEq(amount1, 115792089237316195423570985007226406215939081747436879206741300988257197096959);
	}

	function testFuzz_amounts(
		uint256 liquidity,
		uint160 priceCur,
		uint160 priceLower,
		uint160 priceUpper
	) public pure returns (uint256, uint256)
	{
		vm.assume(priceLower < priceUpper);

		(uint256 amount0, uint256 amount1) = LPMath.amounts(
			liquidity,
			priceCur,
			priceLower,
			priceUpper
		);

		if (priceCur >= priceUpper) {
			assertEq(amount0, 0);
		}

		if (priceCur <= priceLower) {
			assertEq(amount1, 0);
		}

		if (liquidity < type(uint128).max) {
			(uint256 amount0_, uint256 amount1_) = LPMath.amounts(
				liquidity + 1,
				priceCur,
				priceLower,
				priceUpper
			);

			assertGe(amount0_, amount0);
			assertGe(amount1_, amount1);
		}

		if (priceCur < type(uint160).max) {
			(uint256 amount0_, uint256 amount1_) = LPMath.amounts(
				liquidity,
				priceCur + 1,
				priceLower,
				priceUpper
			);

			assertLe(amount0_, amount0);
			assertGe(amount1_, amount1);

			if (priceCur < priceLower) {
				assertEq(amount0_, amount0);
			}

			if (priceCur >= priceUpper) {
				assertEq(amount1_, amount1);
			}
		}

		if (priceLower + 1 < priceUpper) {
			(uint256 amount0_, uint256 amount1_) = LPMath.amounts(
				liquidity,
				priceCur,
				priceLower + 1,
				priceUpper
			);

			assertLe(amount0_, amount0);
			assertLe(amount1_, amount1);

			if (priceCur > priceLower) {
				assertEq(amount0_, amount0);
			}
		}

		if (priceUpper < type(uint160).max) {
			(uint256 amount0_, uint256 amount1_) = LPMath.amounts(
				liquidity,
				priceCur,
				priceLower,
				priceUpper + 1
			);

			assertGe(amount0_, amount0);
			assertGe(amount1_, amount1);

			if (priceCur <= priceUpper) {
				assertEq(amount1_, amount1);
			}
		}

		return (amount0, amount1);
	}

	function testFuzz_amounts_ticks(
		uint256 liquidity,
		int24 tickCur,
		int24 tickUpper
	) public pure
	{
		vm.assume(tickCur >= TickMath.MIN_TICK);
		vm.assume(tickUpper > tickCur);
		vm.assume(tickUpper <= TickMath.MAX_TICK);

		uint160 priceCur = TickMath.getSqrtRatioAtTick(tickCur);
		uint160 priceCurInv = TickMath.getSqrtRatioAtTick(-tickCur);
		uint160 priceLower = TickMath.getSqrtRatioAtTick(-tickUpper);
		uint160 priceUpper = TickMath.getSqrtRatioAtTick(tickUpper);

		(uint256 amount0,) = LPMath.amounts(
			liquidity,
			priceCurInv,
			priceLower,
			priceCurInv
		);

		(,uint256 amount1) = LPMath.amounts(
			liquidity,
			priceCur,
			priceCur,
			priceUpper
		);

		assertEq(amount0, amount1);
	}

	/// forge-config: default.allow_internal_expect_revert = true
	function testFuzzRevert_amounts(
		uint160 liquidity,
		uint160 priceCur,
		uint160 priceLower,
		uint160 priceUpper
	) public
	{
		vm.assume(priceLower >= priceUpper);

		vm.expectRevert("LPM_A");
		LPMath.amounts(liquidity, priceCur, priceLower, priceUpper);
	}
}
