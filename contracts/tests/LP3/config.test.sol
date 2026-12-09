// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.27;

import { LP3, LP3Test, TickMath } from "./LP3Test.sol";

contract TestLP3 is LP3Test
{

function test_configSwap() public
{
	address pool = address(LP.POOL());

	vm.prank(ADMIN);
	LP.configSwap(pool, 500);
	assertEq(LP.SWAP_RANGE(), 79247967079631601766367806747);

	vm.prank(ADMIN);
	LP.configSwap(pool, type(uint64).max - 1);
	assertEq(LP.SWAP_RANGE(), 340282366920947686816964718008867159);

	vm.prank(ADMIN);
	LP.configSwap(pool, type(uint64).max);
	assertEq(LP.SWAP_RANGE(), 340282366920947686826188090045721685);
}

function testFuzz_configSwap(uint64 range) public
{
	vm.assume(range > 0);
	address pool = address(LP.POOL());

	vm.prank(ADMIN);
	LP.configSwap(pool, range);
	uint160 range0 = LP.SWAP_RANGE();

	if (range < type(uint64).max) {
		range += 1;
	}

	vm.prank(ADMIN);
	LP.configSwap(pool, range);
	uint160 range1 = LP.SWAP_RANGE();

	assertGe(range1, range0);
}

function testRevert_configSwap_range() public
{
	address pool = address(LP.POOL());

	vm.prank(ADMIN);
	vm.expectRevert(LP3.LP_CS.selector);
	LP.configSwap(pool, 0);
}

function testFuzzRevert_configSwap_permissions(address sender) public
{
	vm.assume(sender != ADMIN);
	address pool = address(LP.POOL());

	vm.prank(sender);
	vm.expectRevert(LP3.LP_UA.selector);
	LP.configSwap(pool, 1);
}

function testFuzzRevert_configSwap_pool(address pool) public
{
	vm.assume(pool != address(LP.POOL()));

	vm.prank(ADMIN);
	vm.expectRevert();
	LP.configSwap(pool, 1);
}

function test_configMint() public
{
	vm.prank(ADMIN);
	LP.configMint(150000, 100000);
	assertEq(LP.MINT_RANGE(), 1397);
	assertEq(LP.MINT_THRESHOLD(), 953);

	uint64 max = type(uint64).max - 1;
	vm.prank(ADMIN);
	LP.configMint(max, max);
	assertEq(LP.MINT_RANGE(), 305474);
	assertEq(LP.MINT_THRESHOLD(), 305474);

	max = type(uint64).max;
	vm.prank(ADMIN);
	LP.configMint(max, max);
	assertEq(LP.MINT_RANGE(), TickMath.MAX_TICK * 2 + 1);
	assertEq(LP.MINT_THRESHOLD(), TickMath.MAX_TICK * 2 + 1);
}

function testFuzz_configMint(uint64 range, uint64 threshold) public
{
	vm.assume(range >= threshold);
	vm.assume(threshold > 200);

	vm.prank(ADMIN);
	LP.configMint(range, threshold);
	int24 mintRange0 = LP.MINT_RANGE();
	int24 mintThreshold0 = LP.MINT_THRESHOLD();

	if (range < type(uint64).max) {
		range += 1;
	}
	if (threshold < type(uint64).max) {
		threshold += 1;
	}

	vm.prank(ADMIN);
	LP.configMint(range, threshold);
	int24 mintRange1 = LP.MINT_RANGE();
	int24 mintThreshold1 = LP.MINT_THRESHOLD();

	assertGe(mintRange1, mintRange0);
	assertGe(mintThreshold1, mintThreshold0);
}

function testFuzzRevert_configMint_permissions(address sender) public
{
	vm.assume(sender != ADMIN && sender != OPERATOR);

	vm.prank(sender);
	vm.expectRevert(LP3.LP_UO.selector);
	LP.configMint(201, 201);
}

function testFuzzRevert_configMint_range(uint64 range, uint64 threshold) public
{
	vm.assume(range < threshold);
	vm.assume(threshold > 200);

	vm.prank(ADMIN);
	vm.expectRevert(LP3.LP_CR.selector);
	LP.configMint(range, threshold);
}

function testFuzzRevert_configMint_threshold(uint64 range, uint64 threshold) public
{
	vm.assume(range >= threshold);
	vm.assume(range < type(uint64).max);
	vm.assume(threshold <= 200);

	vm.prank(ADMIN);
	vm.expectRevert(LP3.LP_CT.selector);
	LP.configMint(range, threshold);
}

function test_configRatelimit() public
{
	LP3.Ratelimit[] memory ratelimit = new LP3.Ratelimit[](2);
	ratelimit[0] = LP3.Ratelimit({ range: 2 minutes, count: 4 });
	ratelimit[1] = LP3.Ratelimit({ range: 1 minutes, count: 3 });

	vm.prank(ADMIN);
	LP.configRatelimit(ratelimit);
}

function testRevert_configRatelimit() public
{
	LP3.Ratelimit[] memory ratelimit = new LP3.Ratelimit[](2);
	ratelimit[0] = LP3.Ratelimit({ range: 1 minutes, count: 3 });
	ratelimit[1] = LP3.Ratelimit({ range: 2 minutes, count: 4 });

	vm.prank(ADMIN);
	vm.expectRevert(LP3.LP_CL.selector);
	LP.configRatelimit(ratelimit);
}

function testFuzzRevert_configRatelimit_permissions(address sender) public
{
	vm.assume(sender != ADMIN);

	vm.prank(sender);
	vm.expectRevert(LP3.LP_UA.selector);
	LP.configRatelimit(new LP3.Ratelimit[](0));
}

}
