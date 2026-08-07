// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { IERC20, IUniswapV3SwapCallback, SafeCast, Swap3 } from "src/Swap3.sol";

contract Swap3Wrapper is Swap3
{
	constructor(address factory) Swap3(factory) {}

	function computeAddress(
		address token0,
		address token1,
		uint24 fee
	) public view returns (address)
	{
		return _computeAddress(token0, token1, fee);
	}
}

contract Pool3
{
	/// forge-lint: disable-start(screaming-snake-case-immutable)
	address public immutable factory;
	address public immutable token0;
	address public immutable token1;
	uint24 public immutable fee;
	/// forge-lint: disable-end(screaming-snake-case-immutable)

	constructor(
		address factory_,
		address token0_,
		address token1_,
		uint24 fee_
	)
	{
		require(factory_ != address(0));
		require(token0_ != address(0));
		require(token1_ != address(0));

		factory = factory_;
		token0 = token0_;
		token1 = token1_;
		fee = fee_;
	}

	function slot0() public pure
		returns (uint160, int24, uint16, uint16, uint16, uint8, bool)
	{
		return (1 << 96, 0, 0, 0, 0, 0, false);
	}

	function swap(
		address recipient,
		bool zeroForOne,
		int256 amount,
		uint160,
		bytes calldata data
	) public returns (int256, int256)
	{
		if (zeroForOne) {
			IUniswapV3SwapCallback(msg.sender)
				.uniswapV3SwapCallback(amount, -amount, data);
			require(IERC20(token1).transfer(recipient, SafeCast.toUint256(amount)));
			return (amount, -amount);
		} else {
			IUniswapV3SwapCallback(msg.sender)
				.uniswapV3SwapCallback(-amount, amount, data);
			require(IERC20(token0).transfer(recipient, SafeCast.toUint256(amount)));
			return (-amount, amount);
		}
	}
}
