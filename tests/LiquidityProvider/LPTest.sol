// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.30;

import { Test } from "testing/Test.sol";
import { TickMath } from "src/LPMath.sol";
import { LiquidityProviderWrapper } from "src/tests/LiquidityProviderWrapper.sol";
import { Pool } from "src/tests/Pool.sol";

contract LPTest is Test
{
	address immutable RECIPIENT = vm.addr(1);
	address immutable ADMIN = vm.addr(2);
	address immutable FACTORY = deployCode("PoolFactory.sol");

	/// forge-lint: disable-start(mixed-case-variable)
	Pool POOL;
	LiquidityProviderWrapper LP;
	/// forge-lint: disable-end(mixed-case-variable)

	function setUp() public
	{
		_setUp(1 << 96, 10);

		vm.label(RECIPIENT, "RECIPIENT");
		vm.label(ADMIN, "ADMIN");

		targetContract(address(POOL));
		targetContract(address(LP));
		targetSender(RECIPIENT);
		targetSender(ADMIN);
	}

	function _setUp(uint160 price, int24 spacing) internal
	{
		require(spacing == 1 || spacing == 10 || spacing == 60);

		int24 lower = TickMath.MIN_TICK / spacing * spacing;
		int24 upper = TickMath.MAX_TICK / spacing * spacing + int8(spacing > 1 ? 1 : 0);

		vm.assume(price >= TickMath.getSqrtRatioAtTick(lower));
		vm.assume(price < TickMath.getSqrtRatioAtTick(upper));

		/// forge-lint: disable-next-line(unsafe-typecast)
		uint24 fee = spacing <= 1 ? 100 : uint24(spacing) * 50;
		POOL = new Pool(FACTORY, fee, spacing, price);

		address pool_ = address(POOL.POOL());
		vm.prank(ADMIN);
		LP = new LiquidityProviderWrapper(pool_, RECIPIENT);

		vm.label(address(POOL), "POOL");
		vm.label(address(LP), "LP");
	}
}
