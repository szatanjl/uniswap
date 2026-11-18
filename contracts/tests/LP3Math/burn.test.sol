// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.27;

import { Test } from "std-ext/Test.sol";
import { LP3Math, TickMath } from "src/LP3Math.sol";
import { Pool3 } from "tests/helpers/Pool3.sol";

contract TestLP3Math is Test
{

address immutable FACTORY = deployCode("Pool3Factory.sol");

function testFuzz_burn(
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
	uint256 liquidity_ =
		LP3Math.burn(amount1, priceCur, priceLower, priceUpper);
	assertGt(liquidity_, 0);

	Pool3 pool = new Pool3(FACTORY, 0, 1, priceCur);
	vm.assume(liquidity_ <= pool.maxLiquidityPerTick());
	// Cast is safe because liquidity_ <= pool.maxLiquidityPerTick() which is uint128
	// forge-lint: disable-next-item(unsafe-typecast)
	uint128 liquidity = uint128(liquidity_);

	pool.mint(tickLower, tickUpper, pool.maxLiquidityPerTick());
	{
		(uint256 amount0_, uint256 amount1_) =
			pool.burn(tickLower, tickUpper, liquidity);
		uint256 amount = LP3Math.as1(amount0_, priceCur) + amount1_;
		assertGt(amount, amount1);
	}

	pool.mint(tickLower, tickUpper, liquidity);
	{
		(uint256 amount0_, uint256 amount1_) =
			pool.burn(tickLower, tickUpper, liquidity - 1);
		uint256 amount = LP3Math.as1(amount0_, priceCur) + amount1_;
		assertLe(amount, amount1);
	}
}

/// forge-config: default.allow_internal_expect_revert = true
function testFuzzRevert_burn(
	uint256 amount1,
	uint160 priceCur,
	uint160 priceLower,
	uint160 priceUpper
) public
{
	vm.assume(priceLower >= priceUpper);

	vm.expectRevert(LP3Math.LPM_A.selector);
	LP3Math.burn(amount1, priceCur, priceLower, priceUpper);
}

}
