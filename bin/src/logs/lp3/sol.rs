#![expect(
	clippy::too_many_arguments,
	reason = "Generated code from solidity types",
)]

use alloy::sol;

sol!
{

contract LiquidityProvider
{
	event LP_Kill();
	event LP_Kill0(bool swap);
	event LP_Kill1(bool swap);

	event LP_WithdrawAll0(uint256 amount, bool transfer);
	event LP_WithdrawAll1(uint256 amount, bool transfer);
	event LP_Withdraw0(
		uint256 requested, uint256 withdrawn,
		bool burn, bool swap, bool transfer
	);
	event LP_Withdraw1(
		uint256 requested, uint256 withdrawn,
		bool burn, bool swap, bool transfer
	);

	event LP_Configure(
		uint64 swapRange,
		uint64 mintRange,
		uint64 mintThreshold
	);
	event LP_Reallocate();
	event LP_Collect();

	event LP_Burn(
		uint128 liquidity, uint256 burned0, uint256 burned1,
		uint128 collected0, uint128 collected1
	);
	event LP_Swap(int256 amount0, int256 amount1, bool limit);
	event LP_RecalculateTicks(
		uint160 price,
		uint160 oldThresholdLower, uint160 oldThresholdUpper,
		uint160 newThresholdLower, uint160 newThresholdUpper,
		uint160 oldRangeLower, uint160 oldRangeUpper,
		uint160 newRangeLower, uint160 newRangeUpper
	);
	event LP_Mint(uint256 amount0, uint256 amount1, uint128 liquidity);
}

}
