// SPDX-License-Identifier: UNLICENSED
pragma solidity >=0.7.0;

interface ITickMathOrig
{
	/// forge-lint: disable-start(mixed-case-function)
	function MIN_TICK() external pure returns (int24);
	function MAX_TICK() external pure returns (int24);
	function MIN_SQRT_RATIO() external pure returns (uint160);
	function MAX_SQRT_RATIO() external pure returns (uint160);
	/// forge-lint: disable-end(mixed-case-function)

	function getSqrtRatioAtTick(int24 tick) external pure returns (uint160);
	function getTickAtSqrtRatio(uint160 ratio) external pure returns (int24);
}
