// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { LP3Test, LiquidityProvider3, TickMath } from "./LP3Test.sol";

contract TestLiquidityProvider3 is LP3Test
{
	function test_configure() public
	{
		vm.prank(ADMIN);
		LP.configureSwap(500);
		vm.prank(ADMIN);
		LP.configureMint(150000, 100000);

		assertEq(LP.SWAP_RANGE(), 79247967079631601766367806747);
		assertEq(LP.MINT_RANGE(), 1397);
		assertEq(LP.MINT_THRESHOLD(), 953);

		uint64 max = type(uint64).max - 1;
		vm.prank(ADMIN);
		LP.configureSwap(max);
		vm.prank(ADMIN);
		LP.configureMint(max, max);

		assertEq(LP.SWAP_RANGE(), 340282366920947686816964718008867159);
		assertEq(LP.MINT_RANGE(), 305474);
		assertEq(LP.MINT_THRESHOLD(), 305474);

		max = type(uint64).max;
		vm.prank(ADMIN);
		LP.configureSwap(max);
		vm.prank(ADMIN);
		LP.configureMint(max, max);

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
		LP.configureSwap(swapRange);
		vm.prank(ADMIN);
		LP.configureMint(mintRange, mintThreshold);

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
		LP.configureSwap(swapRange);
		vm.prank(ADMIN);
		LP.configureMint(mintRange, mintThreshold);

		uint160 swapRange1 = LP.SWAP_RANGE();
		int24 mintRange1 = LP.MINT_RANGE();
		int24 mintThreshold1 = LP.MINT_THRESHOLD();

		assertGe(swapRange1, swapRange0);
		assertGe(mintRange1, mintRange0);
		assertGe(mintThreshold1, mintThreshold0);
	}

	function testRevert_configureSwap() public
	{
		vm.prank(ADMIN);
		vm.expectRevert("LP_CS");
		LP.configureSwap(0);
	}

	function testFuzzRevert_configureSwap_permissions(
		address caller
	) public
	{
		vm.assume(caller != ADMIN);

		vm.expectRevert("LPS_A");
		LP.configureSwap(1);
	}

	function testFuzzRevert_configureMint_permissions(
		address caller
	) public
	{
		vm.assume(caller != ADMIN && caller != OPERATOR);

		vm.expectRevert("LPS_O");
		LP.configureMint(201, 201);
	}

	function testFuzzRevert_configureMint_range(
		uint64 range,
		uint64 threshold
	) public
	{
		vm.assume(range < threshold);
		vm.assume(threshold > 200);

		vm.prank(ADMIN);
		vm.expectRevert("LP_CR");
		LP.configureMint(range, threshold);
	}

	function testFuzzRevert_configureMint_threshold(
		uint64 range,
		uint64 threshold
	) public
	{
		vm.assume(range >= threshold);
		vm.assume(range < type(uint64).max);
		vm.assume(threshold <= 200);

		vm.prank(ADMIN);
		vm.expectRevert("LP_CT");
		LP.configureMint(range, threshold);
	}

	function test_configureRatelimit() public
	{
		LiquidityProvider3.Ratelimit[] memory ratelimit = new LiquidityProvider3.Ratelimit[](2);
		ratelimit[0] = LiquidityProvider3.Ratelimit({ range: 2 minutes, count: 4 });
		ratelimit[1] = LiquidityProvider3.Ratelimit({ range: 1 minutes, count: 3 });

		vm.prank(ADMIN);
		LP.configureRatelimit(ratelimit);
	}

	function testRevert_configureRatelimit() public
	{
		LiquidityProvider3.Ratelimit[] memory ratelimit = new LiquidityProvider3.Ratelimit[](2);
		ratelimit[0] = LiquidityProvider3.Ratelimit({ range: 1 minutes, count: 3 });
		ratelimit[1] = LiquidityProvider3.Ratelimit({ range: 2 minutes, count: 4 });

		vm.prank(ADMIN);
		vm.expectRevert("LP_CL");
		LP.configureRatelimit(ratelimit);
	}

	function testFuzzRevert_configureRatelimit_permissions(
		address caller
	) public
	{
		vm.assume(caller != ADMIN);

		vm.expectRevert("LPS_A");
		LP.configureRatelimit(new LiquidityProvider3.Ratelimit[](0));
	}
}
