// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { LiquidityProvider } from "src/LiquidityProvider.sol";

contract LiquidityProviderWrapper is LiquidityProvider
{
	constructor(address pool, address recipient)
		LiquidityProvider(pool, recipient)
	{}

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
}
