// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.30;

import { IERC20 } from "std/contracts/interfaces/IERC20.sol";
import { IUniswapV3Pool } from "uniswap/contracts/interfaces/IUniswapV3Pool.sol";
import { LPMath, TickMath } from "./LPMath.sol";

contract LiquidityProvider
{
	address public immutable RECIPIENT;
	address public immutable ADMIN;

	IUniswapV3Pool public immutable POOL;
	IERC20 public immutable TOKEN0;
	IERC20 public immutable TOKEN1;

	/// forge-lint: disable-start(mixed-case-variable)

	uint160 public SWAP_RANGE = 79247967079631601766367806747;  // 0.05%
	int24 public MINT_RANGE     = 1397;  // 15%
	int24 public MINT_THRESHOLD = 953;   // 10%

	struct Prices {
		uint160 lower;
		uint160 upper;
	}
	Prices public m_prices;

	struct Ticks {
		int24 lower;
		int24 upper;
	}
	Ticks public m_range;
	Ticks public m_threshold;

	/// forge-lint: disable-end(mixed-case-variable)

	constructor(address pool, address recipient)
	{
		require(pool != address(0));
		require(recipient != address(0));
		require(pool != recipient);

		address admin = msg.sender;
		require(admin != address(0));
		require(admin != pool);
		require(admin != recipient);

		IUniswapV3Pool _pool = IUniswapV3Pool(pool);

		RECIPIENT = recipient;
		ADMIN = admin;

		POOL = _pool;
		TOKEN0 = IERC20(_pool.token0());
		TOKEN1 = IERC20(_pool.token1());

		_recalculateTicks();
	}


	function withdrawAll0() public returns (bool)
	{
		require(msg.sender == RECIPIENT, "LP_WA0");

		uint256 amount = TOKEN0.balanceOf(address(this));

		return TOKEN0.transfer(msg.sender, amount);
	}

	function withdrawAll1() public returns (bool)
	{
		require(msg.sender == RECIPIENT, "LP_WA1");

		uint256 amount = TOKEN1.balanceOf(address(this));

		return TOKEN1.transfer(msg.sender, amount);
	}


	function configure(
		uint64 swapRange,
		uint64 mintRange,
		uint64 mintThreshold
	) public
	{
		require(msg.sender == ADMIN, "LP_CA");
		require(mintRange >= mintThreshold, "LP_CR");

		SWAP_RANGE = LPMath.sqrtRatio(swapRange);
		MINT_RANGE = TickMath.getTickAtSqrtRatio(LPMath.sqrtRatio(mintRange));
		MINT_THRESHOLD = TickMath.getTickAtSqrtRatio(LPMath.sqrtRatio(mintThreshold));

		require(SWAP_RANGE > (1 << 96), "LP_CS");
		require(MINT_RANGE >= MINT_THRESHOLD, "LP_CR");
		require(MINT_THRESHOLD > 1, "LP_CT");
	}


	function _recalculateTicks() internal
	{
		(,int24 tick,,,,,) = POOL.slot0();
		int24 spacing = POOL.tickSpacing();

		(m_range.lower, m_range.upper) =
			LPMath.tickRange(tick, spacing, MINT_RANGE);
		(m_threshold.lower, m_threshold.upper) =
			LPMath.tickRange(tick, spacing, MINT_THRESHOLD);

		m_prices.lower = TickMath.getSqrtRatioAtTick(m_range.lower);
		m_prices.upper = TickMath.getSqrtRatioAtTick(m_range.upper);
	}
}
