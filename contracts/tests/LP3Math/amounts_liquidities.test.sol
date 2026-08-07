// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { Test } from "std-ext/Test.sol";
import { LP3Math } from "src/LP3Math.sol";

contract TestLP3Math is Test
{
	function test_amounts_liquidities() public pure
	{
		testFuzz_amounts_liquidities(
			300464594736735059,
			2904970568429990933522828764646007092,
			83719939582075845372,
			648409950901680509011345807826844708964376
		);
		testFuzz_amounts_liquidities(
			1127502612735790907745349727,
			471864409945,
			55198112107,
			3726999561678171581784787844115852589545
		);
	}

	function testFuzz_amounts_liquidities(
		uint256 liquidity,
		uint160 priceCur,
		uint160 priceLower,
		uint160 priceUpper
	) public pure
	{
		vm.assume(priceLower < priceUpper);

		(uint256 amount0, uint256 amount1) = LP3Math.amounts(
			liquidity,
			priceCur,
			priceLower,
			priceUpper
		);

		(uint256 liquidity0, uint256 liquidity1) = LP3Math.liquidities(
			amount0,
			amount1,
			priceCur,
			priceLower,
			priceUpper
		);

		vm.assume(
			(amount0 > type(uint32).max && amount0 < type(uint256).max) ||
			(amount1 > type(uint32).max && amount1 < type(uint256).max)
		);

		if (amount0 > type(uint32).max && amount0 < type(uint256).max) {
			assertLe(liquidity0, liquidity);
			if (liquidity - liquidity0 > 1) {
				assertApproxEqRel(liquidity0, liquidity, 1e9);
			}
		}

		if (amount1 > type(uint32).max && amount1 < type(uint256).max) {
			assertLe(liquidity1, liquidity);
			if (liquidity - liquidity1 > 1) {
				assertApproxEqRel(liquidity1, liquidity, 1e9);
			}
		}
	}

	function test_liquidities_amounts() public pure
	{
		testFuzz_liquidities_amounts(
			76508495785703880957,
			267143905,
			4773964501146412663,
			1461501637330902918203684832716283019655932542972
		);
		testFuzz_liquidities_amounts(
			33215450283080,
			1461501637330902918203684832716283019655932542973,
			3497286211,
			521119273916869575761833505130450
		);
	}

	function testFuzz_liquidities_amounts(
		uint256 amount,
		uint160 priceCur,
		uint160 priceLower,
		uint160 priceUpper
	) public pure
	{
		vm.assume(priceLower < priceUpper);

		(uint256 liquidity0,) = LP3Math.liquidities(
			amount,
			0,
			priceCur,
			priceLower,
			priceUpper
		);
		(,uint256 liquidity1) = LP3Math.liquidities(
			0,
			amount,
			priceCur,
			priceLower,
			priceUpper
		);

		vm.assume(
			(liquidity0 > type(uint32).max && liquidity0 < type(uint256).max) ||
			(liquidity1 > type(uint32).max && liquidity1 < type(uint256).max)
		);

		if (liquidity0 > type(uint32).max && liquidity0 < type(uint256).max) {
			(uint256 amount0,) = LP3Math.amounts(
				liquidity0,
				priceCur,
				priceLower,
				priceUpper
			);
			assertLe(amount0, amount);
			if (amount - amount0 > 1) {
				assertApproxEqRel(amount0, amount, 1e9);
			}
		}

		if (liquidity1 > type(uint32).max && liquidity1 < type(uint256).max) {
			(,uint256 amount1) = LP3Math.amounts(
				liquidity1,
				priceCur,
				priceLower,
				priceUpper
			);
			assertLe(amount1, amount);
			if (amount - amount1 > 1) {
				assertApproxEqRel(amount1, amount, 1e9);
			}
		}
	}
}
