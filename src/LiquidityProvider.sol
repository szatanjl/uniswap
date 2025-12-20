// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.30;

import { IERC20 } from "std/contracts/interfaces/IERC20.sol";
import { IUniswapV3Pool } from "uniswap/contracts/interfaces/IUniswapV3Pool.sol";

contract LiquidityProvider
{
	address public immutable RECIPIENT;
	address public immutable ADMIN;

	IUniswapV3Pool public immutable POOL;
	IERC20 public immutable TOKEN0;
	IERC20 public immutable TOKEN1;

	constructor(address pool, address recipient)
	{
		require(pool != address(0));
		require(recipient != address(0));
		require(pool != recipient);

		address admin = msg.sender;
		require(admin != address(0));
		require(admin != pool);
		require(admin != recipient);

		IUniswapV3Pool _pool = IUniswapV3Pool(pool);

		RECIPIENT = recipient;
		ADMIN = admin;

		POOL = _pool;
		TOKEN0 = IERC20(_pool.token0());
		TOKEN1 = IERC20(_pool.token1());
	}
}
