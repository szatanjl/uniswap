#![expect(
	clippy::too_many_arguments,
	reason = "Generated code from solidity types",
)]

use alloy::sol;

sol!
{

#[sol(rpc)]
contract LP3
{
	#[derive(Debug, PartialEq, Eq, Hash)]
	struct Ratelimit {
		uint256 range;
		uint256 count;
	}

	event LP_ConfigOperator(uint256 id, address operator);
	event LP_ConfigSwap(uint256 id, address pool, uint64 range);
	event LP_ConfigMint(uint256 id, uint64 range, uint64 threshold);
	event LP_ConfigRatelimit(uint256 id, Ratelimit[] ratelimit);

	event LP_Kill(
		uint256 id,
		uint256 liquidity, bool zeroForOne, uint160 priceLimit
	);
	event LP_Withdraw(uint256 id, address token, uint256 amount);
	event LP_Withdraw0(
		uint256 id,
		uint256 requested, uint256 withdrawn,
		bool burn, bool swap, bool limit
	);
	event LP_Withdraw1(
		uint256 id,
		uint256 requested, uint256 withdrawn,
		bool burn, bool swap, bool limit
	);

	event LP_Reallocate(uint256 id, uint256 normBefore, uint256 normAfter);
	event LP_Collect(uint256 id, uint256 normBefore, uint256 normAfter);
	event LP_Burn(
		uint256 id,
		uint128 liquidity, uint256 burned0, uint256 burned1,
		uint128 collected0, uint128 collected1
	);
	event LP_Swap(uint256 id, int256 amount0, int256 amount1, bool limit);
	event LP_RecalculateTicks(
		uint256 id,
		uint160 price,
		uint160 oldThresholdLower, uint160 oldThresholdUpper,
		uint160 newThresholdLower, uint160 newThresholdUpper,
		uint160 oldRangeLower, uint160 oldRangeUpper,
		uint160 newRangeLower, uint160 newRangeUpper
	);
	event LP_Mint(
		uint256 id,
		uint256 amount0, uint256 amount1, uint128 liquidity
	);

	function m_events() public returns (uint256);
}

}
