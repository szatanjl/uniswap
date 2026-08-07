// SPDX-License-Identifier: UNLICENSED
pragma solidity =0.7.6;

import { UniswapV3PoolDeployer } from "uniswap3/contracts/UniswapV3PoolDeployer.sol";
import { IPool3Factory } from "./IPool3Factory.sol";

contract Pool3Factory is IPool3Factory, UniswapV3PoolDeployer
{
	function create(
		address token0,
		address token1,
		uint24 fee,
		int24 spacing
	) public override returns (address)
	{
		require(token0 != address(0));
		require(token1 != address(0));
		require(token0 != token1);

		return deploy(address(this), token0, token1, fee, spacing);
	}
}
