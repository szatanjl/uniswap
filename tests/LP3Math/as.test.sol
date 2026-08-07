// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { Test } from "std-ext/Test.sol";
import { LP3Math, TickMath } from "src/LP3Math.sol";

contract TestLP3Math is Test
{
	function test_as0() public pure
	{
		assertEq(testFuzz_as0(1, 0), type(uint256).max);
		assertEq(testFuzz_as0(1000000, 0), type(uint256).max);
		assertEq(testFuzz_as0(type(uint256).max - 1, 0), type(uint256).max);
		assertEq(testFuzz_as0(type(uint256).max, 0), type(uint256).max);

		assertEq(testFuzz_as0(0, 1), 0);
		assertEq(testFuzz_as0(1, 1), 6277101735386680763835789423207666416102355444464034512896);
		assertEq(testFuzz_as0(1000000, 1), 6277101735386680763835789423207666416102355444464034512896000000);
		assertEq(testFuzz_as0(type(uint256).max - 1, 1), type(uint256).max);
		assertEq(testFuzz_as0(type(uint256).max, 1), type(uint256).max);

		assertEq(testFuzz_as0(0, 1 << 95), 0);
		assertEq(testFuzz_as0(1, 1 << 95), 4);
		assertEq(testFuzz_as0(1000000, 1 << 95), 4000000);
		assertEq(testFuzz_as0(type(uint256).max - 1, 1 << 95), type(uint256).max);
		assertEq(testFuzz_as0(type(uint256).max, 1 << 95), type(uint256).max);

		assertEq(testFuzz_as0(0, 1 << 96), 0);
		assertEq(testFuzz_as0(1, 1 << 96), 1);
		assertEq(testFuzz_as0(1000000, 1 << 96), 1000000);
		assertEq(testFuzz_as0(type(uint256).max - 1, 1 << 96), type(uint256).max - 1);
		assertEq(testFuzz_as0(type(uint256).max, 1 << 96), type(uint256).max);

		assertEq(testFuzz_as0(0, 1 << 97), 0);
		assertEq(testFuzz_as0(1, 1 << 97), 0);
		assertEq(testFuzz_as0(1000000, 1 << 97), 250000);
		assertEq(testFuzz_as0(type(uint256).max - 1, 1 << 97), (type(uint256).max - 1) / 4);
		assertEq(testFuzz_as0(type(uint256).max, 1 << 97), type(uint256).max / 4);

		assertEq(testFuzz_as0(0, type(uint160).max - 1), 0);
		assertEq(testFuzz_as0(1, type(uint160).max - 1), 0);
		assertEq(testFuzz_as0(1000000, type(uint160).max - 1), 0);
		assertEq(testFuzz_as0(type(uint256).max - 1, type(uint160).max - 1), 340282366920938463463374607431768211456);
		assertEq(testFuzz_as0(type(uint256).max, type(uint160).max - 1), 340282366920938463463374607431768211456);

		assertEq(testFuzz_as0(0, type(uint160).max), 0);
		assertEq(testFuzz_as0(1, type(uint160).max), 0);
		assertEq(testFuzz_as0(1000000, type(uint160).max), 0);
		assertEq(testFuzz_as0(type(uint256).max - 1, type(uint160).max), 340282366920938463463374607431768211456);
		assertEq(testFuzz_as0(type(uint256).max, type(uint160).max), 340282366920938463463374607431768211456);
	}

	function testFuzz_as0(
		uint256 amount,
		uint160 price
	) public pure returns (uint256)
	{
		uint256 amountAs0 = LP3Math.as0(amount, price);

		if (price > (1 << 96)) {
			assertLe(amountAs0, amount);
		} else if (price < (1 << 96)) {
			assertGe(amountAs0, amount);
		} else {
			assertEq(amountAs0, amount);
		}

		if (amount < type(uint256).max) {
			uint256 amount_ = LP3Math.as0(amount + 1, price);
			assertGe(amount_, amountAs0);
		}

		if (price < type(uint160).max) {
			uint256 amount_ = LP3Math.as0(amount, price + 1);
			assertLe(amount_, amountAs0);
		}

		return amountAs0;
	}

	function test_as1() public pure
	{
		assertEq(testFuzz_as1(0, 0), 0);
		assertEq(testFuzz_as1(1, 0), 0);
		assertEq(testFuzz_as1(1000000, 0), 0);
		assertEq(testFuzz_as1(type(uint256).max - 1, 0), 0);
		assertEq(testFuzz_as1(type(uint256).max, 0), 0);

		assertEq(testFuzz_as1(0, 1), 0);
		assertEq(testFuzz_as1(1, 1), 0);
		assertEq(testFuzz_as1(1000000, 1), 0);
		assertEq(testFuzz_as1(type(uint256).max - 1, 1), 18446744073709551615);
		assertEq(testFuzz_as1(type(uint256).max, 1), 18446744073709551615);

		assertEq(testFuzz_as1(0, 1 << 95), 0);
		assertEq(testFuzz_as1(1, 1 << 95), 0);
		assertEq(testFuzz_as1(1000000, 1 << 95), 250000);
		assertEq(testFuzz_as1(type(uint256).max - 1, 1 << 95), (type(uint256).max - 1) / 4);
		assertEq(testFuzz_as1(type(uint256).max, 1 << 95), type(uint256).max / 4);

		assertEq(testFuzz_as1(0, 1 << 96), 0);
		assertEq(testFuzz_as1(1, 1 << 96), 1);
		assertEq(testFuzz_as1(1000000, 1 << 96), 1000000);
		assertEq(testFuzz_as1(type(uint256).max - 1, 1 << 96), type(uint256).max - 1);
		assertEq(testFuzz_as1(type(uint256).max, 1 << 96), type(uint256).max);

		assertEq(testFuzz_as1(0, 1 << 97), 0);
		assertEq(testFuzz_as1(1, 1 << 97), 4);
		assertEq(testFuzz_as1(1000000, 1 << 97), 4000000);
		assertEq(testFuzz_as1(type(uint256).max - 1, 1 << 97), type(uint256).max);
		assertEq(testFuzz_as1(type(uint256).max, 1 << 97), type(uint256).max);

		assertEq(testFuzz_as1(0, type(uint160).max - 1), 0);
		assertEq(testFuzz_as1(1, type(uint160).max - 1), 340282366920938463463374607431768211455);
		assertEq(testFuzz_as1(1000000, type(uint160).max - 1), 340282366920938463463374607431768211455999999);
		assertEq(testFuzz_as1(type(uint256).max - 1, type(uint160).max - 1), type(uint256).max);
		assertEq(testFuzz_as1(type(uint256).max, type(uint160).max - 1), type(uint256).max);

		assertEq(testFuzz_as1(0, type(uint160).max), 0);
		assertEq(testFuzz_as1(1, type(uint160).max), 340282366920938463463374607431768211455);
		assertEq(testFuzz_as1(1000000, type(uint160).max), 340282366920938463463374607431768211455999999);
		assertEq(testFuzz_as1(type(uint256).max - 1, type(uint160).max), type(uint256).max);
		assertEq(testFuzz_as1(type(uint256).max, type(uint160).max), type(uint256).max);
	}

	function testFuzz_as1(
		uint256 amount,
		uint160 price
	) public pure returns (uint256)
	{
		uint256 amountAs1 = LP3Math.as1(amount, price);

		if (price > (1 << 96)) {
			assertGe(amountAs1, amount);
		} else if (price < (1 << 96)) {
			assertLe(amountAs1, amount);
		} else {
			assertEq(amountAs1, amount);
		}

		if (amount < type(uint256).max) {
			uint256 amount_ = LP3Math.as1(amount + 1, price);
			assertGe(amount_, amountAs1);
		}

		if (price < type(uint160).max) {
			uint256 amount_ = LP3Math.as1(amount, price + 1);
			assertGe(amount_, amountAs1);
		}

		return amountAs1;
	}

	function test_as_ticks() public pure
	{
		testFuzz_as_ticks(
			1242892680150310533391713691080852942613282504079293536138,
			859999
		);
	}

	function testFuzz_as_ticks(uint256 amount, int24 tick) public pure
	{
		vm.assume(tick >= TickMath.MIN_TICK);
		vm.assume(tick <= TickMath.MAX_TICK);

		uint160 price = TickMath.getSqrtRatioAtTick(tick);
		uint160 priceInv = TickMath.getSqrtRatioAtTick(-tick);

		uint256 amount0 = LP3Math.as0(amount, price);
		uint256 amount1 = LP3Math.as1(amount, priceInv);

		vm.assume(amount0 > type(uint32).max);
		vm.assume(amount0 < type(uint256).max);
		vm.assume(amount1 > type(uint32).max);
		vm.assume(amount1 < type(uint256).max);

		assertApproxEqRel(amount0, amount1, 1e9);
	}

	function test_as0_as1() public pure
	{
		testFuzz_as0_as1(
			728474795819150534522417517339593014591,
			32589992011292312537369439722689851279696420
		);
	}

	function testFuzz_as0_as1(uint256 amount, uint160 price) public pure
	{
		uint256 amountAs0 = LP3Math.as0(amount, price);

		vm.assume(amountAs0 > type(uint32).max);
		vm.assume(amountAs0 < type(uint256).max);

		uint256 amount_ = LP3Math.as1(amountAs0, price);

		assertLe(amount_, amount);
		if (amount - amount_ > 1) {
			assertApproxEqRel(amount_, amount, 1e9);
		}
	}

	function test_as1_as0() public pure
	{
		testFuzz_as1_as0(
			6502802690757188404148425063,
			78282016609603156331
		);
	}

	function testFuzz_as1_as0(uint256 amount, uint160 price) public pure
	{
		uint256 amountAs1 = LP3Math.as1(amount, price);

		vm.assume(amountAs1 > type(uint32).max);
		vm.assume(amountAs1 < type(uint256).max);

		uint256 amount_ = LP3Math.as0(amountAs1, price);

		assertLe(amount_, amount);
		if (amount - amount_ > 1) {
			assertApproxEqRel(amount_, amount, 1e9);
		}
	}
}
