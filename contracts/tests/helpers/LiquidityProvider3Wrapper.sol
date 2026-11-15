// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { LiquidityProvider3 } from "src/LiquidityProvider3.sol";

contract LiquidityProvider3Wrapper is LiquidityProvider3
{
	constructor(address pool, address recipient)
		LiquidityProvider3(pool, recipient)
	{}

	function ratelimitLength() public view returns (uint256)
	{
		return m_ratelimit.length;
	}

	function balance() public view returns (uint256, uint256)
	{
		uint256 amount0 = TOKEN0.balanceOf(address(this));
		uint256 amount1 = TOKEN1.balanceOf(address(this));
		return (amount0, amount1);
	}

	function liquidity() public view returns (uint128)
	{
		(uint128 liquidity_,,,,) = POOL.positions(
			keccak256(abi.encodePacked(
				address(this),
				m_range.lower,
				m_range.upper
			))
		);
		return liquidity_;
	}

	function tryMint() public
	{
		POOL.mint(address(this), m_range.lower, m_range.upper, 1, "");
	}

	function burn(uint256 liquidity_) public
	{
		_burn(liquidity_);
	}

	function swap() public
	{
		_swap();
	}

	function recalculateTicks() public
	{
		_recalculateTicks();
	}

	function mint() public
	{
		_mint();
	}

	function _overflow() internal view override
	{
	}
}
