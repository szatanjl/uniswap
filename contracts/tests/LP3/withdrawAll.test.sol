// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.27;

import { LP3, LP3Test } from "./LP3Test.sol";

contract TestLP3 is LP3Test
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

	vm.prank(ADMIN);
	LP.withdrawAll0();

	(uint256 amount0, uint256 amount1) = LP.balance();
	assertEq(amount0, 0);
	assertEq(amount1, 0);

	(uint256 amount0_, uint256 amount1_) = POOL.balanceOf(ADMIN);
	assertEq(amount0_, amount);
	assertEq(amount1_, 0);
}

function testFuzzRevert_withdrawAll0(address sender) public
{
	vm.assume(sender != ADMIN);

	vm.prank(sender);
	vm.expectRevert(LP3.LP_UA.selector);
	LP.withdrawAll0();
}

function testFuzz_withdrawAll1(uint256 amount) public
{
	POOL.transfer(address(LP), 0, amount);

	vm.prank(ADMIN);
	LP.withdrawAll1();

	(uint256 amount0, uint256 amount1) = LP.balance();
	assertEq(amount0, 0);
	assertEq(amount1, 0);

	(uint256 amount0_, uint256 amount1_) = POOL.balanceOf(ADMIN);
	assertEq(amount0_, 0);
	assertEq(amount1_, amount);
}

function testFuzzRevert_withdrawAll1(address sender) public
{
	vm.assume(sender != ADMIN);

	vm.prank(sender);
	vm.expectRevert(LP3.LP_UA.selector);
	LP.withdrawAll1();
}

}
