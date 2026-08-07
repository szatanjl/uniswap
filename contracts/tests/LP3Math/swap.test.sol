// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { SafeCast } from "std/contracts/utils/math/SafeCast.sol";
import { Test, console } from "std-ext/Test.sol";
import { LP3Math, TickMath } from "src/LP3Math.sol";
import { Pool3 } from "tests/helpers/Pool3.sol";

contract TestLP3Math is Test
{
	uint256 constant MAX_DIFF_ABS = 157_286;
	uint256 constant MAX_DIFF_REL = 0.0044e18;

	address immutable FACTORY = deployCode("Pool3Factory.sol");

	function test_swap() public
	{
		testFuzz_swap(
			2,
			14788085,
			226917482277,
			type(uint160).max
		);
		testFuzz_swap(
			3717963707077046067374037,
			2,
			883128493741487590142289748383141635,
			type(uint160).max
		);
	}

	function testFuzz_swap(
		uint104 initAmount0,
		uint104 initAmount1,
		uint160 price,
		uint160 range
	) public
	{
		vm.assume(price >= TickMath.getSqrtRatioAtTick(TickMath.MIN_TICK + 65));
		vm.assume(price < TickMath.getSqrtRatioAtTick(TickMath.MAX_TICK - 64));
		vm.assume(range > (1 << 96));

		uint256 amount0 = initAmount0;
		uint256 amount1 = initAmount1;
		int24 tick = TickMath.getTickAtSqrtRatio(price);

		(int256 amount, uint160 priceLimit) =
			LP3Math.swap(amount0, amount1, price, range);

		if (amount != 0) {
			Pool3 pool = new Pool3(FACTORY, 0, 1, price);

			vm.pauseTracing();
			vm.pauseGasMetering();
			uint128 max = pool.maxLiquidityPerTick();
			for (int24 i = 1; i <= 65; i++) {
				pool.mint(tick - i, tick + i, max);
			}
			vm.resumeGasMetering();
			vm.resumeTracing();

			(int256 amount0_, int256 amount1_) =
				pool.swap(priceLimit < price, amount, priceLimit);

			if (amount0_ < 0) {
				amount0 += SafeCast.toUint256(-amount0_);
			} else {
				amount0 -= SafeCast.toUint256(amount0_);
			}

			if (amount1_ < 0) {
				amount1 += SafeCast.toUint256(-amount1_);
			} else {
				amount1 -= SafeCast.toUint256(amount1_);
			}

			vm.assume(pool.price() > price || pool.price() > priceLimit);
			vm.assume(pool.price() < price || pool.price() < priceLimit);

			price = pool.price();
		}

		uint256 amount0As1 = LP3Math.as1(amount0, price);
		uint256 amount1As0 = LP3Math.as0(amount1, price);
		uint256 diff0 = amount0 > amount1As0 ?
			amount0 - amount1As0 :
			amount1As0 - amount0;
		uint256 diff1 = amount1 > amount0As1 ?
			amount1 - amount0As1 :
			amount0As1 - amount1;

		if (diff0 > MAX_DIFF_ABS && diff1 > MAX_DIFF_ABS) {
			console.log("AMOUNT0", amount0, amount1As0, diff0);
			console.log("AMOUNT1", amount1, amount0As1, diff1);

			assertApproxEqRel(amount0, amount1As0, MAX_DIFF_REL);
			assertApproxEqRel(amount1, amount0As1, MAX_DIFF_REL);
		}
	}

	function test_priceLimit0() public pure
	{
		assertEq(testFuzz_priceLimit0(TickMath.MIN_SQRT_RATIO + 2, (1 << 96) + 1), TickMath.MIN_SQRT_RATIO + 3);
		assertEq(testFuzz_priceLimit0(1 << 96, (1 << 96) + 1), (1 << 96) + 1);
		assertEq(testFuzz_priceLimit0(TickMath.MAX_SQRT_RATIO - 2, (1 << 96) + 1), TickMath.MAX_SQRT_RATIO - 1);

		assertEq(testFuzz_priceLimit0(TickMath.MIN_SQRT_RATIO + 2, type(uint160).max), 79231140648861317632104595455);
		assertEq(testFuzz_priceLimit0(1 << 64, type(uint160).max), 340282366920938463463374607431768211455);
		assertEq(testFuzz_priceLimit0(1 << 96, type(uint160).max), TickMath.MAX_SQRT_RATIO - 1);
		assertEq(testFuzz_priceLimit0(TickMath.MAX_SQRT_RATIO - 2, type(uint160).max), TickMath.MAX_SQRT_RATIO - 1);
	}

	function testFuzz_priceLimit0(
		uint160 price,
		uint160 range
	) public pure returns (uint160)
	{
		vm.assume(price > TickMath.MIN_SQRT_RATIO + 1);
		vm.assume(price < TickMath.MAX_SQRT_RATIO - 1);
		vm.assume(range > (1 << 96));

		uint160 limit = LP3Math.priceLimit0(price, range);

		assertGt(limit, price);
		assertLt(limit, TickMath.MAX_SQRT_RATIO);

		if (price < TickMath.MAX_SQRT_RATIO - 2) {
			uint160 limit_ = LP3Math.priceLimit0(price + 1, range);
			assertGe(limit_, limit);
		}

		if (range < type(uint160).max) {
			uint160 limit_ = LP3Math.priceLimit0(price, range + 1);
			assertGe(limit_, limit);
		}

		return limit;
	}

	/// forge-config: default.allow_internal_expect_revert = true
	function testFuzzRevert_priceLimit0_price(
		uint160 price,
		uint160 range
	) public
	{
		vm.assume(price >= TickMath.MAX_SQRT_RATIO - 1);
		vm.assume(range > (1 << 96));

		vm.expectRevert("LPM_P0P");
		LP3Math.priceLimit0(price, range);
	}

	/// forge-config: default.allow_internal_expect_revert = true
	function testFuzzRevert_priceLimit0_range(
		uint160 price,
		uint160 range
	) public
	{
		vm.assume(price < TickMath.MAX_SQRT_RATIO - 1);
		vm.assume(range <= (1 << 96));

		vm.expectRevert("LPM_P0R");
		LP3Math.priceLimit0(price, range);
	}

	function test_priceLimit1() public pure
	{
		assertEq(testFuzz_priceLimit1(TickMath.MIN_SQRT_RATIO + 2, (1 << 96) + 1), TickMath.MIN_SQRT_RATIO + 1);
		assertEq(testFuzz_priceLimit1(1 << 96, (1 << 96) + 1), (1 << 96) - 1);
		assertEq(testFuzz_priceLimit1(TickMath.MAX_SQRT_RATIO - 2, (1 << 96) + 1), 1461446703485210103287273052185542771667626266809);

		assertEq(testFuzz_priceLimit1(TickMath.MIN_SQRT_RATIO + 2, type(uint160).max), TickMath.MIN_SQRT_RATIO + 1);
		assertEq(testFuzz_priceLimit1(1 << 96, type(uint160).max), TickMath.MIN_SQRT_RATIO + 1);
		assertEq(testFuzz_priceLimit1(1 << 128, type(uint160).max), 18446744073709551616);
		assertEq(testFuzz_priceLimit1(TickMath.MAX_SQRT_RATIO - 2, type(uint160).max), 79225184544522180923402520649);
	}

	function testFuzz_priceLimit1(
		uint160 price,
		uint160 range
	) public pure returns (uint160)
	{
		vm.assume(price > TickMath.MIN_SQRT_RATIO + 1);
		vm.assume(price < TickMath.MAX_SQRT_RATIO - 1);
		vm.assume(range > (1 << 96));

		uint160 limit = LP3Math.priceLimit1(price, range);

		assertLt(limit, price);
		assertGt(limit, TickMath.MIN_SQRT_RATIO);

		if (price < type(uint160).max) {
			uint160 limit_ = LP3Math.priceLimit1(price + 1, range);
			assertGe(limit_, limit);
		}

		if (range < type(uint160).max) {
			uint160 limit_ = LP3Math.priceLimit1(price, range + 1);
			assertLe(limit_, limit);
		}

		return limit;
	}

	/// forge-config: default.allow_internal_expect_revert = true
	function testFuzzRevert_priceLimit1_price(
		uint160 price,
		uint160 range
	) public
	{
		vm.assume(price <= TickMath.MIN_SQRT_RATIO + 1);
		vm.assume(range > (1 << 96));

		vm.expectRevert("LPM_P1P");
		LP3Math.priceLimit1(price, range);
	}

	/// forge-config: default.allow_internal_expect_revert = true
	function testFuzzRevert_priceLimit1_range(
		uint160 price,
		uint160 range
	) public
	{
		vm.assume(price > TickMath.MIN_SQRT_RATIO + 1);
		vm.assume(range <= (1 << 96));

		vm.expectRevert("LPM_P1R");
		LP3Math.priceLimit1(price, range);
	}
}
