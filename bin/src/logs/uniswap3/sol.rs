#![expect(
	clippy::missing_asserts_for_indexing, clippy::too_many_arguments,
	reason = "Generated code from solidity types",
)]

use alloy::sol;

sol!
{

#[sol(rpc)]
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

	event Flash(
		address indexed sender,
		address indexed recipient,
		uint256 amount0,
		uint256 amount1,
		uint256 paid0,
		uint256 paid1
	);

	function feeGrowthGlobal0X128() external view returns (uint256);
	function feeGrowthGlobal1X128() external view returns (uint256);
	function protocolFees()
		external view returns (uint128 token0, uint128 token1);

	function liquidity() external view returns (uint128);
	function slot0() external view returns (
		uint160 sqrtPriceX96,
		int24 tick,
		uint16 observationIndex,
		uint16 observationCardinality,
		uint16 observationCardinalityNext,
		uint8 feeProtocol,
		bool unlocked
	);

	function tickSpacing() external view returns (int24);
	function tickBitmap(int16 wordPosition)
		external view returns (uint256);
	function ticks(int24 tick) external view returns (
		uint128 liquidityGross,
		int128 liquidityNet,
		uint256 feeGrowthOutside0X128,
		uint256 feeGrowthOutside1X128,
		int56 tickCumulativeOutside,
		uint160 secondsPerLiquidityOutsideX128,
		uint32 secondsOutside,
		bool initialized
	);
}

#[sol(rpc)]
contract Pool3
{
	function POOL() public view returns (address);

	function initialize(uint160 price) public;

	function mint(
		int24 lower,
		int24 upper,
		uint128 liquidity
	) public returns (uint256 amount0, uint256 amount1);

	function burn(
		int24 lower,
		int24 upper,
		uint128 liquidity
	) public returns (uint256 amount0, uint256 amount1);

	function swap(
		bool zeroForOne,
		int256 amount,
		uint160 priceLimit
	) public returns (int256 amount0, int256 amount1);

	function flash(
		uint256 amount0,
		uint256 amount1,
		uint256 paid0,
		uint256 paid1
	) public;
}

}
