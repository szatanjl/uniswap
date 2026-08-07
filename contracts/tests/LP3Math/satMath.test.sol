// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { Test } from "std-ext/Test.sol";
import { LP3Math, Math } from "src/LP3Math.sol";

contract TestLP3Math is Test
{
	function test_price2() public pure
	{
		testFuzz_price2(
			340282366920938463463374607431768211456,
			1461501637330902918203684832716283019655932542976
		);
	}

	function testFuzz_price2(uint248 price1, uint248 price2) public pure
	{
		(uint256 prod, uint8 shr) = LP3Math._price2(price1, price2);

		if (prod <= 0 || shr <= 0) {
			assertEq(prod, uint256(price1) * uint256(price2));
		} else {
			assertGe(prod, 1 << 254);
		}
	}

	function testFuzz_satMulDiv(uint256 x, uint256 y, uint256 d) public pure
	{
		uint256 r = LP3Math._satMulDiv(x, y, d);

		(uint256 high,) = Math.mul512(x, y);
		if (high < d) {
			assertEq(r, Math.mulDiv(x, y, d));
		} else {
			assertEq(r, type(uint256).max);
		}
	}

	function testFuzz_satMulShr(uint256 x, uint256 y, uint8 shr) public pure
	{
		uint256 r = LP3Math._satMulShr(x, y, shr);

		(uint256 high,) = Math.mul512(x, y);
		if ((high >> shr) <= 0) {
			assertEq(r, Math.mulShr(x, y, shr));
		} else {
			assertEq(r, type(uint256).max);
		}
	}

	function testFuzz_satShlDiv(uint256 x, uint8 shl, uint256 d) public pure
	{
		uint256 r = LP3Math._satShlDiv(x, shl, d);

		/// forge-lint: disable-next-line(incorrect-shift)
		(uint256 high,) = Math.mul512(x, 1 << shl);
		if (high < d) {
			/// forge-lint: disable-next-line(incorrect-shift)
			assertEq(r, Math.mulDiv(x, 1 << shl, d));
		} else {
			assertEq(r, type(uint256).max);
		}
	}

	function testFuzz_mul512_satDiv512(uint256 x, uint256 y) public pure
	{
		(uint256 high, uint256 low) = Math.mul512(x, y);
		uint256 x_ = LP3Math._satDiv512(high, low, y);
		uint256 y_ = LP3Math._satDiv512(high, low, x);

		if (y != 0) {
			assertEq(x_, x);
		} else {
			assertEq(x_, type(uint256).max);
		}

		if (x != 0) {
			assertEq(y_, y);
		} else {
			assertEq(y_, type(uint256).max);
		}
	}

	function testFuzz_satDiv512_mul512(
		uint256 high,
		uint256 low,
		uint256 x
	) public pure
	{
		uint256 y = LP3Math._satDiv512(high, low, x);
		vm.assume(y < type(uint256).max);

		(uint256 high_, uint256 low_) = Math.mul512(x, y);
		uint256 mod = addmod(
			mulmod(mulmod(high, 1 << 128, x), 1 << 128, x),
			low,
			x
		);

		if (low >= mod) {
			assertEq(high_, high);
			assertEq(low_, low - mod);
		} else {
			assertEq(high_, high - 1);
			assertEq(low_, type(uint256).max - mod + low + 1);
		}
	}
}
