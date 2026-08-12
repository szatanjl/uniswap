#![expect(
	clippy::missing_asserts_for_indexing, clippy::too_many_arguments,
	reason = "Generated code from solidity types",
)]

use alloy::sol;

sol!
{

interface IUniswapV3Pool
{
	event Initialize(uint160 sqrtPriceX96, int24 tick);

	event Mint(
		address sender,
		address indexed owner,
		int24 indexed tickLower,
		int24 indexed tickUpper,
		uint128 amount,
		uint256 amount0,
		uint256 amount1
	);

	event Burn(
		address indexed owner,
		int24 indexed tickLower,
		int24 indexed tickUpper,
		uint128 amount,
		uint256 amount0,
		uint256 amount1
	);

	event Swap(
		address indexed sender,
		address indexed recipient,
		int256 amount0,
		int256 amount1,
		uint160 sqrtPriceX96,
		uint128 liquidity,
		int24 tick
	);
}

}
