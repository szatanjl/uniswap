// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { Script } from "std-ext/Script.sol";
import { Pool3 } from "tests/helpers/Pool3.sol";
import { LiquidityProvider3 } from "src/LiquidityProvider3.sol";

contract GenerateScript is Script
{
	uint256 constant ADMIN = 0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80;
	address constant OPERATOR = 0x70997970C51812dc3A010C7d01b50e0d17dc79C8;
	address constant POOL = 0xe7f1725E7734CE288F8367e1Bb143E90bb3F0512;
	address constant LP = 0x9fE46736679d2D9a65F0992F2272dE9f3c7fa6e0;

	function run(int24 spacing) public
	{
		require(spacing == 1 || spacing == 10 || spacing == 60 || spacing == 200);
		// Cast is safe because spacing >= 1 && spacing <= 200
		// forge-lint: disable-next-item(unsafe-typecast)
		uint24 fee = spacing <= 1 ? 100 : uint24(spacing) * 50;

		vm.broadcast(ADMIN);
		address factory = deployCode("Pool3Factory.sol");

		vm.broadcast(ADMIN);
		Pool3 pool = new Pool3(factory, fee, spacing, 0);

		address pool_ = address(pool.POOL());
		vm.broadcast(ADMIN);
		LiquidityProvider3 lp = new LiquidityProvider3(pool_);
		vm.broadcast(ADMIN);
		lp.configureOperator(OPERATOR);

		assert(address(pool) == POOL);
		assert(address(lp) == LP);
	}
}
