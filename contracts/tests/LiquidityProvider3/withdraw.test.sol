// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { LP3Math, LP3Test, TickMath, console } from "./LP3Test.sol";

contract TestLiquidityProvider3 is LP3Test
{
	uint256 constant MAX_DIFF_ABS_1 = 48_953;
	uint256 constant MAX_DIFF_REL_1 = 0.000099e18;

	uint256 constant MAX_DIFF_ABS_10 = 379_974;
	uint256 constant MAX_DIFF_REL_10 = 0.00095e18;

	uint256 constant MAX_DIFF_ABS_60 = 2_173_876;
	uint256 constant MAX_DIFF_REL_60 = 0.0034e18;

	function test_withdraws() public
	{
		testFuzz_withdraw0(
			34761586179831078484,
			60436788227272945793114761,
			59301087,
			296435462644553188954707168
		);
		testFuzz_withdraw0(
			2534478091162449315492,
			8751859949203554900539493868793,
			16537020120269988,
			7702427589909865874828385019298
		);
		testFuzz_withdraw0(
			1620541222903354960771421613,
			191672676852,
			409377035,
			886253624434
		);
		testFuzz_withdraw0(
			261791765587956478793099,
			18831283894426467320,
			132266129,
			29709515013808357742
		);
		testFuzz_withdraw1(
			15405191197832753281123,
			14332020049659447914315,
			190437623,
			449488958
		);
		testFuzz_withdraw0(
			357117943727054,
			23067541949025177573323678465080423674,
			1890985863,
			74194895232566326393243383816205198731
		);
	}

	function testFuzz_withdraw0(
		uint160 price,
		uint128 amount0,
		uint128 amount1,
		uint128 withdraw
	) public
	{
		vm.assume(price > TickMath.MIN_SQRT_RATIO + 1);
		vm.assume(price < TickMath.MAX_SQRT_RATIO - 1);

		_setUp(price, amount0, amount1);
		LP.mint();
		(uint256 amount0Before, uint256 amount1Before) = LP.balance();
		uint160 priceLimit = LP3Math.priceLimit0(price, LP.SWAP_RANGE());

		vm.prank(ADMIN);
		LP.withdraw0(withdraw, priceLimit);

		vm.expectRevert();
		LP.tryMint();

		uint256 amountAs0 = 0;
		uint256 amountAs1 = 0;
		{
			(uint256 amount0After, uint256 amount1After) = LP.balance();
			if (withdraw <= amount0Before) {
				assertEq(amount0After, amount0Before - withdraw);
				assertEq(amount1After, amount1Before);
			}

			(uint256 amount0Recipient, uint256 amount1Recipient) =
				POOL.balanceOf(ADMIN);
			assertLe(amount0Recipient, withdraw);
			assertEq(amount1Recipient, 0);

			if (amount0Recipient >= withdraw) {
				return;
			}

			assertEq(amount0After, 0);

			amountAs0 = amount0Recipient + LP3Math.as0(amount1After, price);
			amountAs1 = LP3Math.as1(amount0Recipient, price) + amount1After;
		}

		if (LP.liquidity() <= 0) {
			return;
		}

		uint256 maxDiffAbs = MAX_DIFF_ABS_1;
		uint256 maxDiffRel = MAX_DIFF_REL_1;
		if (LP.POOL().tickSpacing() == 10) {
			maxDiffAbs = MAX_DIFF_ABS_10;
			maxDiffRel = MAX_DIFF_REL_10;
		} else if (LP.POOL().tickSpacing() == 60) {
			maxDiffAbs = MAX_DIFF_ABS_60;
			maxDiffRel = MAX_DIFF_REL_60;
		}

		uint256 withdrawAs1 = LP3Math.as1(withdraw, price);

		if (amountAs0 + maxDiffAbs < withdraw &&
		    amountAs1 + maxDiffAbs < withdrawAs1) {
			console.log("SPACING", LP.POOL().tickSpacing());
			console.log("AMOUNT0", amountAs0, withdraw, withdraw - amountAs0);
			console.log("AMOUNT1", amountAs1, withdrawAs1, withdrawAs1 - amountAs1);

			assertApproxEqRel(amountAs0, withdraw, maxDiffRel);
		}
	}

	function testFuzzRevert_withdraw0(address caller) public
	{
		vm.assume(caller != ADMIN);

		uint160 priceLimit = LP3Math.priceLimit0(POOL.price(), LP.SWAP_RANGE());

		vm.prank(caller);
		vm.expectRevert("LPS_A");
		LP.withdraw0(10, priceLimit);
	}

	function testFuzz_withdraw1(
		uint160 price,
		uint128 amount0,
		uint128 amount1,
		uint128 withdraw
	) public
	{
		vm.assume(price > TickMath.MIN_SQRT_RATIO + 1);
		vm.assume(price < TickMath.MAX_SQRT_RATIO - 1);

		_setUp(price, amount0, amount1);
		LP.mint();
		(uint256 amount0Before, uint256 amount1Before) = LP.balance();
		uint160 priceLimit = LP3Math.priceLimit1(price, LP.SWAP_RANGE());

		vm.prank(ADMIN);
		LP.withdraw1(withdraw, priceLimit);

		vm.expectRevert();
		LP.tryMint();

		uint256 amountAs0 = 0;
		uint256 amountAs1 = 0;
		{
			(uint256 amount0After, uint256 amount1After) = LP.balance();
			if (withdraw <= amount1Before) {
				assertEq(amount0After, amount0Before);
				assertEq(amount1After, amount1Before - withdraw);
			}

			(uint256 amount0Recipient, uint256 amount1Recipient) =
				POOL.balanceOf(ADMIN);
			assertEq(amount0Recipient, 0);
			assertLe(amount1Recipient, withdraw);

			if (amount1Recipient >= withdraw) {
				return;
			}

			assertEq(amount1After, 0);

			amountAs0 = LP3Math.as0(amount1Recipient, price) + amount0After;
			amountAs1 = amount1Recipient + LP3Math.as1(amount0After, price);
		}

		if (LP.liquidity() <= 0) {
			return;
		}

		uint256 maxDiffAbs = MAX_DIFF_ABS_1;
		uint256 maxDiffRel = MAX_DIFF_REL_1;
		if (LP.POOL().tickSpacing() == 10) {
			maxDiffAbs = MAX_DIFF_ABS_10;
			maxDiffRel = MAX_DIFF_REL_10;
		} else if (LP.POOL().tickSpacing() == 60) {
			maxDiffAbs = MAX_DIFF_ABS_60;
			maxDiffRel = MAX_DIFF_REL_60;
		}

		uint256 withdrawAs0 = LP3Math.as0(withdraw, price);

		if (amountAs0 + maxDiffAbs < withdrawAs0 &&
		    amountAs1 + maxDiffAbs < withdraw) {
			console.log("SPACING", LP.POOL().tickSpacing());
			console.log("AMOUNT0", amountAs0, withdrawAs0, withdrawAs0 - amountAs0);
			console.log("AMOUNT1", amountAs1, withdraw, withdraw - amountAs1);

			assertApproxEqRel(amountAs1, withdraw, maxDiffRel);
		}
	}

	function testFuzzRevert_withdraw1(address caller) public
	{
		vm.assume(caller != ADMIN);

		uint160 priceLimit = LP3Math.priceLimit1(POOL.price(), LP.SWAP_RANGE());

		vm.prank(caller);
		vm.expectRevert("LPS_A");
		LP.withdraw1(25000, priceLimit);
	}
}
