// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { LP3Test } from "./LP3Test.sol";

contract TestLiquidityProvider3 is LP3Test
{
	function testFuzz_state_allNorm(
		uint160 price,
		uint128 amount0,
		uint128 amount1
	) public
	{
		uint256 seed = price ^ amount0 ^ amount1;
		int24 spacing = int8(seed % 3 == 0 ? 1 : seed % 3 == 1 ? 10 : 60);

		_setUp(price, spacing);
		POOL.transfer(address(LP), amount0, amount1);

		(uint256 allNorm, uint256 all0, uint256 all1,,,,,,,) = LP.state();
		vm.assume(allNorm < POOL.maxLiquidityPerTick() * 2);
		vm.assume(all0 > type(uint32).max);
		vm.assume(all1 > type(uint32).max);

		{
			LP.mint();
			(uint256 allNorm_,,,,,,,,,) = LP.state();
			assertApproxEqRel(allNorm_, allNorm, 1e10);
		}
		{
			vm.prank(ADMIN);
			LP.configureMint(type(uint64).max, type(uint64).max);
			LP.burn(type(uint256).max);
			LP.recalculateTicks();
			LP.mint();
			(uint256 allNorm_,,,,,,,,,) = LP.state();
			assertApproxEqRel(allNorm_, allNorm, 1e10);
		}
		{
			vm.prank(RECIPIENT);
			LP.withdrawAll0();
			vm.prank(RECIPIENT);
			LP.withdrawAll1();
			(
				uint256 allNorm_, uint256 all0_, uint256 all1_,
				,,uint128 liquidity,,,,
			) = LP.state();
			vm.assume(all0_ > type(uint32).max);
			vm.assume(all1_ > type(uint32).max);
			assertApproxEqRel(allNorm_, liquidity * 2, 1e14);
		}
	}
}
