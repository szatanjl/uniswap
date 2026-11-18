// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { Test } from "std-ext/Test.sol";
import { LP3Math, TickMath } from "src/LP3Math.sol";

contract TestLP3Math is Test
{
	function test_liquidities() public pure
	{
		uint256 amount = type(uint256).max / 2;
		uint160 one = 1 << 96;
		uint160 max = type(uint160).max;

		uint256 liquidity0 = 0;
		uint256 liquidity1 = 0;

		(liquidity0, liquidity1) = testFuzz_liquidities(amount, amount, one, one >> 1, one << 1);
		assertEq(liquidity0 / 2, amount);
		assertEq(liquidity1 / 2, amount);

		(liquidity0, liquidity1) = testFuzz_liquidities(amount, amount, one, one >> 2, one << 2);
		assertEq(liquidity0 / 4, amount / 3);
		assertEq(liquidity1 / 4, amount / 3);

		(liquidity0, liquidity1) = testFuzz_liquidities(amount, amount, 1, 1, max);
		assertEq(liquidity0, 730750818665451459101842416358141509827966271488);
		assertEq(liquidity1, type(uint256).max);

		(liquidity0, liquidity1) = testFuzz_liquidities(amount, amount, one, 1, max);
		assertEq(liquidity0, 57896044618658097714924043372037294308723028227884584459520880401943468441599);
		assertEq(liquidity1, 57896044618658097711785492505074704745300443791922124436096156885821385867263);

		(liquidity0, liquidity1) = testFuzz_liquidities(amount, amount, max, 1, max);
		assertEq(liquidity0, type(uint256).max);
		assertEq(liquidity1, 3138550867693340381917894711603833208051177722236312223743);

		(liquidity0, liquidity1) = testFuzz_liquidities(
			type(uint256).max,
			type(uint256).max,
			one,
			TickMath.MIN_SQRT_RATIO,
			TickMath.MAX_SQRT_RATIO
		);
		assertEq(liquidity0, type(uint256).max);
		assertEq(liquidity1, type(uint256).max);

		(liquidity0, liquidity1) = testFuzz_liquidities(
			type(uint256).max,
			type(uint256).max,
			one,
			1,
			max
		);
		assertEq(liquidity0, type(uint256).max);
		assertEq(liquidity1, type(uint256).max);
	}

	// slither-disable-next-line cyclomatic-complexity
	function testFuzz_liquidities(
		uint256 amount0,
		uint256 amount1,
		uint160 priceCur,
		uint160 priceLower,
		uint160 priceUpper
	) public pure returns (uint256, uint256)
	{
		vm.assume(priceLower < priceUpper);

		(uint256 liquidity0, uint256 liquidity1) = LP3Math.liquidities(
			amount0,
			amount1,
			priceCur,
			priceLower,
			priceUpper
		);

		if (priceCur >= priceUpper) {
			assertEq(liquidity0, type(uint256).max);
		}

		if (priceCur <= priceLower) {
			assertEq(liquidity1, type(uint256).max);
		}

		if (amount0 < type(uint256).max) {
			(uint256 liquidity0_, uint256 liquidity1_) = LP3Math.liquidities(
				amount0 + 1,
				amount1,
				priceCur,
				priceLower,
				priceUpper
			);

			assertGe(liquidity0_, liquidity0);
			assertEq(liquidity1_, liquidity1);
		}

		if (amount1 < type(uint256).max) {
			(uint256 liquidity0_, uint256 liquidity1_) = LP3Math.liquidities(
				amount0,
				amount1 + 1,
				priceCur,
				priceLower,
				priceUpper
			);

			assertEq(liquidity0_, liquidity0);
			assertGe(liquidity1_, liquidity1);
		}

		if (priceCur < type(uint160).max) {
			(uint256 liquidity0_, uint256 liquidity1_) = LP3Math.liquidities(
				amount0,
				amount1,
				priceCur + 1,
				priceLower,
				priceUpper
			);

			assertGe(liquidity0_, liquidity0);
			assertLe(liquidity1_, liquidity1);

			if (priceCur < priceLower) {
				assertEq(liquidity0_, liquidity0);
			}

			if (priceCur >= priceUpper) {
				assertEq(liquidity1_, liquidity1);
			}
		}

		if (priceLower + 1 < priceUpper) {
			(uint256 liquidity0_, uint256 liquidity1_) = LP3Math.liquidities(
				amount0,
				amount1,
				priceCur,
				priceLower + 1,
				priceUpper
			);

			assertGe(liquidity0_, liquidity0);
			assertGe(liquidity1_, liquidity1);

			if (priceCur > priceLower) {
				assertEq(liquidity0_, liquidity0);
			}
		}

		if (priceUpper < type(uint160).max) {
			(uint256 liquidity0_, uint256 liquidity1_) = LP3Math.liquidities(
				amount0,
				amount1,
				priceCur,
				priceLower,
				priceUpper + 1
			);

			assertLe(liquidity0_, liquidity0);
			assertLe(liquidity1_, liquidity1);

			if (priceCur <= priceUpper) {
				assertEq(liquidity1_, liquidity1);
			}
		}

		return (liquidity0, liquidity1);
	}

	function testFuzz_liquidities_ticks(
		uint256 amount,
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

		(uint256 liqudity0,) = LP3Math.liquidities(
			amount,
			amount,
			priceCurInv,
			priceLower,
			priceCurInv
		);

		(,uint256 liquidity1) = LP3Math.liquidities(
			amount,
			amount,
			priceCur,
			priceCur,
			priceUpper
		);

		assertEq(liqudity0, liquidity1);
	}

	/// forge-config: default.allow_internal_expect_revert = true
	function testFuzzRevert_liquidities(
		uint256 amount0,
		uint256 amount1,
		uint160 priceCur,
		uint160 priceLower,
		uint160 priceUpper
	) public
	{
		vm.assume(priceLower >= priceUpper);

		vm.expectRevert("LPM_L");
		LP3Math.liquidities(amount0, amount1, priceCur, priceLower, priceUpper);
	}
}
