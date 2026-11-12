// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { LP3Test, TickMath } from "./LP3Test.sol";

contract TestLiquidityProvider3 is LP3Test
{
	function test_configure() public
	{
		vm.prank(ADMIN);
		LP.configure(500, 150000, 100000);

		assertEq(LP.SWAP_RANGE(), 79247967079631601766367806747);
		assertEq(LP.MINT_RANGE(), 1397);
		assertEq(LP.MINT_THRESHOLD(), 953);

		uint64 max = type(uint64).max - 1;
		vm.prank(ADMIN);
		LP.configure(max, max, max);

		assertEq(LP.SWAP_RANGE(), 340282366920947686816964718008867159);
		assertEq(LP.MINT_RANGE(), 305474);
		assertEq(LP.MINT_THRESHOLD(), 305474);

		max = type(uint64).max;
		vm.prank(ADMIN);
		LP.configure(max, max, max);

		assertEq(LP.SWAP_RANGE(), 340282366920947686826188090045721685);
		assertEq(LP.MINT_RANGE(), TickMath.MAX_TICK * 2 + 1);
		assertEq(LP.MINT_THRESHOLD(), TickMath.MAX_TICK * 2 + 1);
	}

	function testFuzz_configure(
		uint64 swapRange,
		uint64 mintRange,
		uint64 mintThreshold
	) public
	{
		vm.assume(swapRange > 0);
		vm.assume(mintRange >= mintThreshold);
		vm.assume(mintThreshold > 200);

		vm.prank(ADMIN);
		LP.configure(swapRange, mintRange, mintThreshold);

		uint160 swapRange0 = LP.SWAP_RANGE();
		int24 mintRange0 = LP.MINT_RANGE();
		int24 mintThreshold0 = LP.MINT_THRESHOLD();

		if (swapRange < type(uint64).max) {
			swapRange += 1;
		}
		if (mintRange < type(uint64).max) {
			mintRange += 1;
		}
		if (mintThreshold < type(uint64).max) {
			mintThreshold += 1;
		}

		vm.prank(ADMIN);
		LP.configure(swapRange, mintRange, mintThreshold);

		uint160 swapRange1 = LP.SWAP_RANGE();
		int24 mintRange1 = LP.MINT_RANGE();
		int24 mintThreshold1 = LP.MINT_THRESHOLD();

		assertGe(swapRange1, swapRange0);
		assertGe(mintRange1, mintRange0);
		assertGe(mintThreshold1, mintThreshold0);
	}

	function testRevert_configure_swap() public
	{
		vm.prank(ADMIN);
		vm.expectRevert("LP_CS");
		LP.configure(0, 201, 201);
	}

	function testFuzzRevert_configure_permissions(
		address caller
	) public
	{
		vm.assume(caller != ADMIN);

		vm.expectRevert("LP_CA");
		LP.configure(1, 201, 201);
	}

	function testFuzzRevert_configure_range(
		uint64 mintRange,
		uint64 mintThreshold
	) public
	{
		vm.assume(mintRange < mintThreshold);
		vm.assume(mintThreshold > 200);

		vm.prank(ADMIN);
		vm.expectRevert("LP_CR");
		LP.configure(1, mintRange, mintThreshold);
	}

	function testFuzzRevert_configure_threshold(
		uint64 mintRange,
		uint64 mintThreshold
	) public
	{
		vm.assume(mintRange >= mintThreshold);
		vm.assume(mintRange < type(uint64).max);
		vm.assume(mintThreshold <= 200);

		vm.prank(ADMIN);
		vm.expectRevert("LP_CT");
		LP.configure(1, mintRange, mintThreshold);
	}
}
