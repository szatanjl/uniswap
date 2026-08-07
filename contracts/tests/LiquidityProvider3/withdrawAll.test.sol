// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { LP3Test } from "./LP3Test.sol";

contract TestLiquidityProvider3 is LP3Test
{
	function testFuzz_transfer(uint256 amount0, uint256 amount1) public
	{
		POOL.transfer(address(LP), amount0, amount1);

		(uint256 amount0_, uint256 amount1_) = LP.balance();
		assertEq(amount0_, amount0);
		assertEq(amount1_, amount1);
	}

	function testFuzz_withdrawAll0(uint256 amount) public
	{
		POOL.transfer(address(LP), amount, 0);

		vm.prank(RECIPIENT);
		assert(LP.withdrawAll0());

		(uint256 amount0, uint256 amount1) = LP.balance();
		assertEq(amount0, 0);
		assertEq(amount1, 0);

		(uint256 amount0_, uint256 amount1_) = POOL.balanceOf(RECIPIENT);
		assertEq(amount0_, amount);
		assertEq(amount1_, 0);
	}

	function testFuzzRevert_withdrawAll0(address caller) public
	{
		vm.assume(caller != RECIPIENT);

		vm.prank(caller);
		vm.expectRevert("LP_WA0");
		LP.withdrawAll0();
	}

	function testFuzz_withdrawAll1(uint256 amount) public
	{
		POOL.transfer(address(LP), 0, amount);

		vm.prank(RECIPIENT);
		assert(LP.withdrawAll1());

		(uint256 amount0, uint256 amount1) = LP.balance();
		assertEq(amount0, 0);
		assertEq(amount1, 0);

		(uint256 amount0_, uint256 amount1_) = POOL.balanceOf(RECIPIENT);
		assertEq(amount0_, 0);
		assertEq(amount1_, amount);
	}

	function testFuzzRevert_withdrawAll1(address caller) public
	{
		vm.assume(caller != RECIPIENT);

		vm.prank(caller);
		vm.expectRevert("LP_WA1");
		LP.withdrawAll1();
	}
}
