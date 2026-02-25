// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.33;

import { SafeCast } from "std/contracts/utils/math/SafeCast.sol";
import { Test } from "std-ext/Test.sol";
import { LPMath, TickMath } from "src/LPMath.sol";
import { Pool } from "tests/helpers/Pool.sol";

contract TestLPMath is Test
{
	address immutable FACTORY = deployCode("PoolFactory.sol");

	function testFuzz_mint(
		uint256 amount0,
		uint256 amount1,
		uint160 priceCur,
		int24 tickLower,
		int24 tickUpper
	) public
	{
		vm.assume(priceCur >= TickMath.MIN_SQRT_RATIO);
		vm.assume(priceCur < TickMath.MAX_SQRT_RATIO);
		vm.assume(tickLower >= TickMath.MIN_TICK);
		vm.assume(tickLower < tickUpper);
		vm.assume(tickUpper <= TickMath.MAX_TICK);

		uint160 priceLower = TickMath.getSqrtRatioAtTick(tickLower);
		uint160 priceUpper = TickMath.getSqrtRatioAtTick(tickUpper);

		uint256 liquidity_ = LPMath.mint(
			amount0,
			amount1,
			priceCur,
			priceLower,
			priceUpper
		);

		Pool pool = new Pool(FACTORY, 0, 1, priceCur);

		vm.assume(liquidity_ <= pool.maxLiquidityPerTick());
		uint128 liquidity = SafeCast.toUint128(liquidity_);

		if (liquidity > 0) {
			(uint256 amount0_, uint256 amount1_) =
				pool.mint(tickLower, tickUpper, liquidity);

			assertLe(amount0_, amount0);
			assertLe(amount1_, amount1);

			pool.burn(tickLower, tickUpper, liquidity);
		}

		if (liquidity < pool.maxLiquidityPerTick()) {
			(uint256 amount0_, uint256 amount1_) =
				pool.mint(tickLower, tickUpper, liquidity + 1);

			assert(amount0_ > amount0 || amount1_ > amount1);
		}
	}

	/// forge-config: default.allow_internal_expect_revert = true
	function testFuzzRevert_mint(
		uint256 amount0,
		uint256 amount1,
		uint160 priceCur,
		uint160 priceLower,
		uint160 priceUpper
	) public
	{
		vm.assume(priceLower >= priceUpper);

		vm.expectRevert("LPM_L");
		LPMath.mint(amount0, amount1, priceCur, priceLower, priceUpper);
	}
}
