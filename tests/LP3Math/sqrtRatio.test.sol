// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { Test } from "std-ext/Test.sol";
import { LP3Math } from "src/LP3Math.sol";

contract TestLP3Math is Test
{
	function test_sqrtRatio() public pure
	{
		assertEq(testFuzz_sqrtRatio(0),      1 << 96);                        // 0%
		assertEq(testFuzz_sqrtRatio(500),    79247967079631601766367806747);  // 0.05%
		assertEq(testFuzz_sqrtRatio(1000),   79267766696949822951113378804);  // 0.1%
		assertEq(testFuzz_sqrtRatio(10000),  79623317895830914510639640423);  // 1%
		assertEq(testFuzz_sqrtRatio(50000),  81184708056111249417064520224);  // 5%
		assertEq(testFuzz_sqrtRatio(75000),  82145507275448009257839676038);  // 7.5%
		assertEq(testFuzz_sqrtRatio(100000), 83095197869223157896060286990);  // 10%
		assertEq(testFuzz_sqrtRatio(125000), 84034156462179209878097907341);  // 12.5%
		assertEq(testFuzz_sqrtRatio(150000), 84962738866485953687210797629);  // 15%
		assertEq(testFuzz_sqrtRatio(type(uint64).max), 340282366920947686826188090045721685);
	}

	function testFuzz_sqrtRatio(uint64 ratio) public pure returns (uint128)
	{
		uint128 sqrtRatio = LP3Math.sqrtRatio(ratio);
		assertGe(sqrtRatio, 1 << 96);
		assertLe(sqrtRatio, 340282366920947686826188090045721685);

		if (ratio < type(uint64).max) {
			uint128 sqrtRatio_ = LP3Math.sqrtRatio(ratio + 1);
			assertGt(sqrtRatio_, sqrtRatio);
		}

		return sqrtRatio;
	}
}
