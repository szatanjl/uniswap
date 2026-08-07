// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { IERC20, SafeERC20 } from "std/contracts/token/ERC20/utils/SafeERC20.sol";
import { SafeCast } from "std/contracts/utils/math/SafeCast.sol";
import { IUniswapV3Pool } from "uniswap3/contracts/interfaces/IUniswapV3Pool.sol";
import { IUniswapV3SwapCallback } from "uniswap3/contracts/interfaces/callback/IUniswapV3SwapCallback.sol";
import { LP3Math } from "./LP3Math.sol";

contract Swap3 is IUniswapV3SwapCallback
{
	using SafeERC20 for IERC20;

	address public immutable ADMIN;
	address public immutable FACTORY;

	// Swap: callback not called by pool
	error SSP(address sender);
	// Swap: no money in exchange
	error SSA(int256 amount0, int256 amount1);
	// Swap: cannot transfer token0
	error SS0(int256 amount0, int256 amount1);
	// Swap: cannot transfer token1
	error SS1(int256 amount0, int256 amount1);

	constructor(address factory)
	{
		require(msg.sender != address(0));
		require(factory != address(0));
		require(factory != msg.sender);

		ADMIN = msg.sender;
		FACTORY = factory;
	}

	function withdraw(address recipient, address token) public
	{
		require(msg.sender == ADMIN, "SWS");
		uint256 amount = IERC20(token).balanceOf(address(this));
		IERC20(token).safeTransfer(recipient, amount);
	}

	function swap(
		address recipient,
		address pool,
		address token,
		uint160 range
	) public returns (int256, int256)
	{
		require(msg.sender == ADMIN, "SSS");

		IUniswapV3Pool pool_ = IUniswapV3Pool(pool);
		(uint160 price,,,,,,) = pool_.slot0();

		if (pool_.token0() == token) {
			IERC20 token_ = IERC20(pool_.token1());
			int256 amount = SafeCast.toInt256(token_.balanceOf(address(this)));
			uint160 limit = LP3Math.priceLimit0(price, range);
			return pool_.swap(recipient, false, amount, limit, "");
		} else if (pool_.token1() == token) {
			IERC20 token_ = IERC20(pool_.token0());
			int256 amount = SafeCast.toInt256(token_.balanceOf(address(this)));
			uint160 limit = LP3Math.priceLimit1(price, range);
			return pool_.swap(recipient, true, amount, limit, "");
		} else {
			revert("SST");
		}
	}

	function uniswapV3SwapCallback(
		int256 amount0,
		int256 amount1,
		bytes calldata
	) external override
	{
		require(amount0 < 0 || amount1 < 0, SSA(amount0, amount1));

		IUniswapV3Pool pool = IUniswapV3Pool(msg.sender);
		require(pool.factory() == FACTORY, SSP(msg.sender));

		address addr = _computeAddress(pool.token0(), pool.token1(), pool.fee());
		require(msg.sender == addr, SSP(msg.sender));

		if (amount0 > 0) {
			// Cast is safe because amount0 > 0
			/// forge-lint: disable-next-line(unsafe-typecast)
			uint256 amount0_ = uint256(amount0);
			require(
				IERC20(pool.token0()).trySafeTransfer(msg.sender, amount0_),
				SS0(amount0, amount1)
			);
		} else if (amount1 > 0) {
			// Cast is safe because amount1 > 0
			/// forge-lint: disable-next-line(unsafe-typecast)
			uint256 amount1_ = uint256(amount1);
			require(
				IERC20(pool.token1()).trySafeTransfer(msg.sender, amount1_),
				SS1(amount0, amount1)
			);
		}
	}

	bytes32 constant POOL_INIT_CODE_HASH = 0xe34f199b19b2b4f47f68442619d555527d244f78a3297ea89325f843f87b8b54;

	function _computeAddress(
		address token0,
		address token1,
		uint24 fee
	) internal view returns (address)
	{
		return address(uint160(uint256(keccak256(abi.encodePacked(
			hex"ff",
			FACTORY,
			keccak256(abi.encode(token0, token1, fee)),
			POOL_INIT_CODE_HASH
		)))));
	}
}
