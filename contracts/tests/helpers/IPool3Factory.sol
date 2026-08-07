// SPDX-License-Identifier: UNLICENSED
pragma solidity >=0.7.0;

interface IPool3Factory
{
	function create(
		address token0,
		address token1,
		uint24 fee,
		int24 spacing
	) external returns (address);
}
