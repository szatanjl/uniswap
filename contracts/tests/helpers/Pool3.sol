// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.20;

import { SafeCast } from "std/contracts/utils/math/SafeCast.sol";
import { IUniswapV3Pool } from "uniswap3/contracts/interfaces/IUniswapV3Pool.sol";
import { IUniswapV3MintCallback } from "uniswap3/contracts/interfaces/callback/IUniswapV3MintCallback.sol";
import { IUniswapV3SwapCallback } from "uniswap3/contracts/interfaces/callback/IUniswapV3SwapCallback.sol";
import { IUniswapV3FlashCallback } from "uniswap3/contracts/interfaces/callback/IUniswapV3FlashCallback.sol";
import { IPool3Factory } from "./IPool3Factory.sol";
import { Token } from "./Token.sol";

contract Pool3 is IUniswapV3MintCallback, IUniswapV3SwapCallback, IUniswapV3FlashCallback
{
	IUniswapV3Pool public immutable POOL;
	Token public immutable TOKEN0;
	Token public immutable TOKEN1;

	constructor(address factory, uint24 fee, int24 spacing, uint160 price_)
	{
		TOKEN0 = new Token("TOKEN0");
		TOKEN1 = new Token("TOKEN1");

		POOL = IUniswapV3Pool(IPool3Factory(factory).create(
			address(TOKEN0),
			address(TOKEN1),
			fee,
			spacing
		));

		if (price_ > 0) {
			POOL.initialize(price_);
		}
	}

	function price() public view returns (uint160)
	{
		(uint160 price_,,,,,,) = POOL.slot0();
		return price_;
	}

	function maxLiquidityPerTick() public view returns (uint128)
	{
		return POOL.maxLiquidityPerTick();
	}

	function liquidity(int24 tick) public view returns (uint128)
	{
		(uint128 liquidity_,,,,,,,) = POOL.ticks(tick);
		return liquidity_;
	}

	function balanceOf(address account) public view returns (uint256, uint256)
	{
		uint256 amount0 = TOKEN0.balanceOf(account);
		uint256 amount1 = TOKEN1.balanceOf(account);
		return (amount0, amount1);
	}

	function balance() public view returns (uint256, uint256)
	{
		return balanceOf(address(POOL));
	}

	function reserves() public view returns (uint256, uint256)
	{
		return balanceOf(address(this));
	}

	function transfer(address to, uint256 amount0, uint256 amount1) public
	{
		require(TOKEN0.transfer(to, amount0));
		require(TOKEN1.transfer(to, amount1));
	}

	function initialize(uint160 price_) public
	{
		POOL.initialize(price_);
	}

	function mint(
		int24 lower,
		int24 upper,
		uint128 liquidity_
	) public returns (uint256, uint256)
	{
		return POOL.mint(address(this), lower, upper, liquidity_, "");
	}

	function burn(
		int24 lower,
		int24 upper,
		uint128 liquidity_
	) public returns (uint256, uint256)
	{
		return POOL.burn(lower, upper, liquidity_);
	}

	function swap(
		bool zeroForOne,
		int256 amount,
		uint160 priceLimit
	) public returns (int256, int256)
	{
		return POOL.swap(address(this), zeroForOne, amount, priceLimit, "");
	}

	function flash(
		uint256 amount0,
		uint256 amount1,
		uint256 paid0,
		uint256 paid1
	) public
	{
		bytes memory data = abi.encode(amount0 + paid0, amount1 + paid1);
		POOL.flash(address(this), amount0, amount1, data);
	}

	function uniswapV3MintCallback(
		uint256 amount0,
		uint256 amount1,
		bytes calldata
	) external override
	{
		if (amount0 > 0) {
			require(TOKEN0.transfer(msg.sender, amount0));
		}
		if (amount1 > 0) {
			require(TOKEN1.transfer(msg.sender, amount1));
		}
	}

	function uniswapV3SwapCallback(
		int256 amount0,
		int256 amount1,
		bytes calldata
	) external override
	{
		if (amount0 > 0) {
			uint256 amount0_ = SafeCast.toUint256(amount0);
			require(TOKEN0.transfer(msg.sender, amount0_));
		}
		if (amount1 > 0) {
			uint256 amount1_ = SafeCast.toUint256(amount1);
			require(TOKEN1.transfer(msg.sender, amount1_));
		}
	}

	function uniswapV3FlashCallback(
		uint256,
		uint256,
		bytes calldata data
	) external override
	{
		(uint256 amount0, uint256 amount1) =
			abi.decode(data, (uint256, uint256));

		if (amount0 > 0) {
			require(TOKEN0.transfer(msg.sender, amount0));
		}
		if (amount1 > 0) {
			require(TOKEN1.transfer(msg.sender, amount1));
		}
	}
}
