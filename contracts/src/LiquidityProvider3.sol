// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { IERC20, SafeERC20 } from "std/contracts/token/ERC20/utils/SafeERC20.sol";
import { ReentrancyGuardTransient } from "std/contracts/utils/ReentrancyGuardTransient.sol";
import { IUniswapV3Pool } from "uniswap3/contracts/interfaces/IUniswapV3Pool.sol";
import { IUniswapV3MintCallback } from "uniswap3/contracts/interfaces/callback/IUniswapV3MintCallback.sol";
import { IUniswapV3SwapCallback } from "uniswap3/contracts/interfaces/callback/IUniswapV3SwapCallback.sol";
import { LP3Math, Math, TickMath } from "./LP3Math.sol";

contract LiquidityProvider3 is IUniswapV3SwapCallback, IUniswapV3MintCallback, ReentrancyGuardTransient
{
	using SafeERC20 for IERC20;

	address public immutable ADMIN = msg.sender;
	address public OPERATOR = address(0);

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

	struct Ratelimit {
		uint256 range;
		uint256 count;
	}
	Ratelimit[] public m_ratelimit;
	uint256[] public m_timestamps;

	/// forge-lint: disable-end(mixed-case-variable)

	// Ratelimit: reallocates limit reached
	error LP_RL(uint256 range, uint256 count);

	// Burn: tokensOwed overflowed - uniswap bug
	error LP_BA(
		uint256 burned0, uint256 burned1,
		uint128 collected0, uint128 collected1
	);

	// Swap: callback not called by pool
	error LP_SP(address sender);
	// Swap: no money in exchange
	error LP_SA(int256 amount0, int256 amount1);
	// Swap: cannot transfer token0
	error LP_S0(int256 amount0, int256 amount1);
	// Swap: cannot transfer token1
	error LP_S1(int256 amount0, int256 amount1);

	// Mint: cannot mint more liquidity
	error LP_ML(int24 tickLower, int24 tickUpper);
	// Mint: callback not called by pool
	error LP_MP(address sender);
	// Mint: cannot transfer token0
	error LP_M0(uint256 amount0, uint256 amount1);
	// Mint: cannot transfer token1
	error LP_M1(uint256 amount0, uint256 amount1);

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

	// slither-disable-next-line unindexed-event-address
	event LP_ConfigureOperator(address operator);
	event LP_ConfigureSwap(uint64 range);
	event LP_ConfigureMint(uint64 range, uint64 threshold);
	event LP_ConfigureRatelimit(Ratelimit[] ratelimit);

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

	modifier admin()
	{
		require(msg.sender != address(0), "LPS_A");
		require(msg.sender == ADMIN, "LPS_A");
		_;
	}

	modifier operator()
	{
		require(msg.sender != address(0), "LPS_O");
		require(msg.sender == ADMIN || msg.sender == OPERATOR, "LPS_O");
		_;
	}

	constructor(address pool_)
	{
		require(msg.sender != address(0));
		require(pool_ != address(0));
		require(pool_ != msg.sender);

		IUniswapV3Pool pool = IUniswapV3Pool(pool_);

		int24 spacing = pool.tickSpacing();
		uint24 fee = pool.fee();
		uint128 max = pool.maxLiquidityPerTick();
		require(
			(spacing == 1 && fee == 100 && max == 191757530477355301479181766273477) ||
			(spacing == 10 && fee == 500 && max == 1917569901783203986719870431555990) ||
			(spacing == 60 && fee == 3000 && max == 11505743598341114571880798222544994) ||
			(spacing == 200 && fee == 10000 && max == 38350317471085141830651933667504588)
		);

		POOL = pool;
		TOKEN0 = IERC20(pool.token0());
		TOKEN1 = IERC20(pool.token1());

		_recalculateTicks();

		m_ratelimit.push(Ratelimit({ range: 365 days, count: 400 }));
		m_ratelimit.push(Ratelimit({ range:  30 days, count:  60 }));
		m_ratelimit.push(Ratelimit({ range:   1 days, count:  10 }));
	}

	function state() public view returns (
		uint256 allNorm,
		uint256 all0,
		uint256 all1,
		uint256 free0,
		uint256 free1,
		uint128 liquidity,
		uint256 locked0,
		uint256 locked1,
		uint128 owed0,
		uint128 owed1
	)
	{
		free0 = TOKEN0.balanceOf(address(this));
		free1 = TOKEN1.balanceOf(address(this));

		(liquidity, owed0, owed1) = _position();

		(uint160 price,,,,,,) = POOL.slot0();
		(locked0, locked1) = LP3Math.amounts(
			liquidity,
			price,
			m_prices.lower,
			m_prices.upper
		);

		all0 = Math.saturatingAdd(
			free0 + locked0 + owed0,
			LP3Math.as0(free1 + locked1 + owed1, price)
		);
		all1 = Math.saturatingAdd(
			LP3Math.as1(free0 + locked0 + owed0, price),
			free1 + locked1 + owed1
		);

		(,allNorm) = LP3Math.liquidities(0, all1, price, 0, type(uint160).max);
	}


	function kill(uint256 liquidity) public nonReentrant operator
	{
		OPERATOR = address(0);
		_burn(liquidity);

		emit LP_Kill();
	}

	function kill0(uint256 liquidity)
		public nonReentrant operator returns (bool)
	{
		OPERATOR = address(0);
		_burn(liquidity);

		// Cast is safe because min(uint256, int256.max) fits in int256
		int256 amount = int256(Math.min(
			TOKEN0.balanceOf(address(this)),
			uint256(type(int256).max)
		));
		uint160 priceLimit = TickMath.MIN_SQRT_RATIO + 1;
		bool swap = _trySwap(true, amount, priceLimit);

		emit LP_Kill0(swap);
		return swap;
	}

	function kill1(uint256 liquidity)
		public nonReentrant operator returns (bool)
	{
		OPERATOR = address(0);
		_burn(liquidity);

		// Cast is safe because min(uint256, int256.max) fits in int256
		int256 amount = int256(Math.min(
			TOKEN1.balanceOf(address(this)),
			uint256(type(int256).max)
		));
		uint160 priceLimit = TickMath.MAX_SQRT_RATIO - 1;
		bool swap = _trySwap(false, amount, priceLimit);

		emit LP_Kill1(swap);
		return swap;
	}


	function withdrawAll0() public nonReentrant admin returns (bool)
	{
		uint256 amount = TOKEN0.balanceOf(address(this));
		bool transfer = TOKEN0.trySafeTransfer(msg.sender, amount);

		emit LP_WithdrawAll0(amount, transfer);
		return transfer;
	}

	function withdrawAll1() public nonReentrant admin returns (bool)
	{
		uint256 amount = TOKEN1.balanceOf(address(this));
		bool transfer = TOKEN1.trySafeTransfer(msg.sender, amount);

		emit LP_WithdrawAll1(amount, transfer);
		return transfer;
	}

	function withdraw0(uint256 amount)
		public nonReentrant admin returns (bool)
	{
		_burn(0);

		uint256 amount0 = TOKEN0.balanceOf(address(this));
		if (amount <= amount0) {
			bool transfer = TOKEN0.trySafeTransfer(msg.sender, amount);
			emit LP_Withdraw0(amount, amount, false, false, transfer);
			return transfer;
		}

		(uint160 price,,,,,,) = POOL.slot0();
		uint256 amountAs1 = LP3Math.as1(amount - amount0, price);
		uint256 amount1 = TOKEN1.balanceOf(address(this));
		bool burn = false;

		if (amountAs1 > amount1) {
			uint256 liquidity = LP3Math.burn(
				amountAs1 - amount1,
				price,
				m_prices.lower,
				m_prices.upper
			);
			if (liquidity > 0) {
				_burn(liquidity);
				burn = true;
			}
		}

		// Cast is safe because min(uint256, int256.max) fits in int256
		int256 amount_ = int256(Math.min(
			Math.min(amountAs1, TOKEN1.balanceOf(address(this))),
			uint256(type(int256).max)
		));
		uint160 priceLimit = LP3Math.priceLimit0(price, SWAP_RANGE);
		bool swap = _trySwap(false, amount_, priceLimit);

		uint256 withdraw = Math.min(amount, TOKEN0.balanceOf(address(this)));
		bool transfer_ = TOKEN0.trySafeTransfer(msg.sender, withdraw);

		emit LP_Withdraw0(amount, withdraw, burn, swap, transfer_);
		return transfer_;
	}

	function withdraw1(uint256 amount)
		public nonReentrant admin returns (bool)
	{
		_burn(0);

		uint256 amount1 = TOKEN1.balanceOf(address(this));
		if (amount <= amount1) {
			bool transfer = TOKEN1.trySafeTransfer(msg.sender, amount);
			emit LP_Withdraw1(amount, amount, false, false, transfer);
			return transfer;
		}

		(uint160 price,,,,,,) = POOL.slot0();
		uint256 amountAs0 = LP3Math.as0(amount - amount1, price);
		uint256 amount0 = TOKEN0.balanceOf(address(this));
		uint256 amount0As1 = LP3Math.as1(amount0, price);
		bool burn = false;

		if (amount - amount1 > amount0As1) {
			uint256 liquidity = LP3Math.burn(
				amount - amount1 - amount0As1,
				price,
				m_prices.lower,
				m_prices.upper
			);
			if (liquidity > 0) {
				_burn(liquidity);
				burn = true;
			}
		}

		// Cast is safe because min(uint256, int256.max) fits in int256
		int256 amount_ = int256(Math.min(
			Math.min(amountAs0, TOKEN0.balanceOf(address(this))),
			uint256(type(int256).max)
		));
		uint160 priceLimit = LP3Math.priceLimit1(price, SWAP_RANGE);
		bool swap = _trySwap(true, amount_, priceLimit);

		uint256 withdraw = Math.min(amount, TOKEN1.balanceOf(address(this)));
		bool transfer_ = TOKEN1.trySafeTransfer(msg.sender, withdraw);

		emit LP_Withdraw1(amount, withdraw, burn, swap, transfer_);
		return transfer_;
	}


	function configureOperator(address operator_) public nonReentrant admin
	{
		// slither-disable-next-line missing-zero-check
		OPERATOR = operator_;

		emit LP_ConfigureOperator(operator_);
	}

	function configureSwap(uint64 swapRange) public nonReentrant admin
	{
		SWAP_RANGE = LP3Math.sqrtRatio(swapRange);
		require(SWAP_RANGE > (1 << 96), "LP_CS");

		emit LP_ConfigureSwap(swapRange);
	}

	function configureMint(uint64 range, uint64 threshold)
		public nonReentrant operator
	{
		require(range >= threshold, "LP_CR");

		if (range < type(uint64).max && threshold < type(uint64).max) {
			MINT_RANGE = TickMath.getTickAtSqrtRatio(LP3Math.sqrtRatio(range));
			MINT_THRESHOLD = TickMath.getTickAtSqrtRatio(LP3Math.sqrtRatio(threshold));
		} else {
			MINT_RANGE = TickMath.MAX_TICK * 2 + 1;
			MINT_THRESHOLD = TickMath.MAX_TICK * 2 + 1;
		}

		require(MINT_RANGE >= MINT_THRESHOLD, "LP_CR");
		require(MINT_THRESHOLD > 1, "LP_CT");

		emit LP_ConfigureMint(range, threshold);
	}

	function configureRatelimit(Ratelimit[] calldata ratelimit)
		public nonReentrant admin
	{
		for (uint256 i = 1; i < ratelimit.length; i++) {
			require(
				ratelimit[i].range < ratelimit[i - 1].range &&
				ratelimit[i].count < ratelimit[i - 1].count,
				"LP_CL"
			);
		}

		delete m_ratelimit;
		for (uint256 i = 0; i < ratelimit.length; i++) {
			m_ratelimit.push(ratelimit[i]);
		}

		emit LP_ConfigureRatelimit(ratelimit);
	}


	function shouldReallocate() public view returns (bool)
	{
		(,int24 tick,,,,,) = POOL.slot0();
		return tick < m_threshold.lower || tick > m_threshold.upper;
	}

	// slither-disable-next-line reentrancy-benign,reentrancy-no-eth
	function reallocate() public nonReentrant operator
	{
		_overflow();
		_ratelimit();
		_burn(type(uint256).max);
		_swap();
		_recalculateTicks();
		_mint();

		emit LP_Reallocate();
	}

	function collect() public nonReentrant operator
	{
		_overflow();
		_burn(0);
		_mint();

		emit LP_Collect();
	}


	function _position() private view returns (
		uint128 liquidity,
		uint128 owed0,
		uint128 owed1
	)
	{
		(liquidity,,, owed0, owed1) = POOL.positions(
			keccak256(abi.encodePacked(
				address(this),
				m_range.lower,
				m_range.upper
			))
		);
	}

	function _overflow() internal view virtual
	{
		uint256 max = type(uint128).max / 1024;
		(,uint256 all0, uint256 all1,,,,,,,) = state();
		require(all0 < max && all1 < max, "LP_OV");
	}

	function _ratelimit() private
	{
		// slither-disable-start timestamp
		/// forge-lint: disable-start(block-timestamp)
		for (uint256 i = 0; i < m_timestamps.length;) {
			if (block.timestamp >= m_timestamps[i] + m_ratelimit[0].range) {
				m_timestamps[i] = m_timestamps[m_timestamps.length - 1];
				m_timestamps.pop();
			} else {
				i++;
			}
		}

		uint256 rlen = m_ratelimit.length;
		uint256 tlen = m_timestamps.length;
		for (uint256 i = 0; i < rlen; i++) {
			uint256 count = 0;
			for (uint256 j = 0; j < tlen; j++) {
				if (block.timestamp < m_timestamps[j] + m_ratelimit[i].range) {
					count++;
				}
			}
			require(
				count < m_ratelimit[i].count,
				LP_RL(m_ratelimit[i].range, m_ratelimit[i].count)
			);
		}
		/// forge-lint: disable-end(block-timestamp)
		// slither-disable-end timestamp

		m_timestamps.push(block.timestamp);
	}

	function _burn(uint256 liquidity) internal
	{
		(uint128 liquidity_,,) = _position();

		if (liquidity_ <= 0) {
			emit LP_Burn(0, 0, 0, 0, 0);
			return;
		}

		// Cast is safe because min(uint256, uint128) = uint128
		liquidity_ = uint128(Math.min(liquidity, liquidity_));
		(uint256 burned0, uint256 burned1) =
			POOL.burn(m_range.lower, m_range.upper, liquidity_);

		(uint128 collected0, uint128 collected1) = POOL.collect(
			address(this),
			m_range.lower,
			m_range.upper,
			type(uint128).max,
			type(uint128).max
		);

		require(
			burned0 <= collected0 && burned1 <= collected1,
			LP_BA(burned0, burned1, collected0, collected1)
		);

		emit LP_Burn(liquidity_, burned0, burned1, collected0, collected1);
	}

	function _swap() internal
	{
		(uint160 price,,,,,,) = POOL.slot0();
		uint256 amount0 = TOKEN0.balanceOf(address(this));
		uint256 amount1 = TOKEN1.balanceOf(address(this));

		(int256 amount, uint160 priceLimit) =
			LP3Math.swap(amount0, amount1, price, SWAP_RANGE);

		if (amount <= 0) {
			emit LP_Swap(0, 0, false);
			return;
		}

		(int256 amount0_, int256 amount1_) = POOL.swap(
			address(this),
			priceLimit < price,
			amount,
			priceLimit,
			""
		);

		(uint160 price_,,,,,,) = POOL.slot0();
		bool limit =
			(price_ > price && price_ >= priceLimit) ||
			(price_ < price && price_ <= priceLimit);

		emit LP_Swap(amount0_, amount1_, limit);
	}

	function _trySwap(
		bool zeroForOne,
		int256 amount,
		uint160 priceLimit
	) internal returns (bool)
	{
		(uint160 price,,,,,,) = POOL.slot0();

		try POOL.swap(address(this), zeroForOne, amount, priceLimit, "")
			returns (int256 amount0, int256 amount1)
		{
			(uint160 price_,,,,,,) = POOL.slot0();
			bool limit =
				(price_ > price && price_ >= priceLimit) ||
				(price_ < price && price_ <= priceLimit);

			emit LP_Swap(amount0, amount1, limit);
			return true;
		} catch {
			return false;
		}
	}

	function uniswapV3SwapCallback(
		int256 amount0,
		int256 amount1,
		bytes calldata
	) external override
	{
		require(msg.sender == address(POOL), LP_SP(msg.sender));
		require(amount0 < 0 || amount1 < 0, LP_SA(amount0, amount1));

		if (amount0 > 0) {
			// Cast is safe because amount0 > 0
			/// forge-lint: disable-next-line(unsafe-typecast)
			uint256 amount0_ = uint256(amount0);
			require(
				TOKEN0.trySafeTransfer(msg.sender, amount0_),
				LP_S0(amount0, amount1)
			);
		} else if (amount1 > 0) {
			// Cast is safe because amount1 > 0
			/// forge-lint: disable-next-line(unsafe-typecast)
			uint256 amount1_ = uint256(amount1);
			require(
				TOKEN1.trySafeTransfer(msg.sender, amount1_),
				LP_S1(amount0, amount1)
			);
		}
	}

	function _recalculateTicks() internal
	{
		(uint160 price, int24 tick,,,,,) = POOL.slot0();
		int24 spacing = POOL.tickSpacing();

		uint160 oldThresholdLower = TickMath.getSqrtRatioAtTick(m_threshold.lower);
		uint160 oldThresholdUpper = TickMath.getSqrtRatioAtTick(m_threshold.upper);

		(m_range.lower, m_range.upper) =
			LP3Math.tickRange(tick, spacing, MINT_RANGE);
		(m_threshold.lower, m_threshold.upper) =
			LP3Math.tickRange(tick, spacing, MINT_THRESHOLD);

		uint160 newThresholdLower = TickMath.getSqrtRatioAtTick(m_threshold.lower);
		uint160 newThresholdUpper = TickMath.getSqrtRatioAtTick(m_threshold.upper);

		uint160 oldRangeLower = m_prices.lower;
		uint160 oldRangeUpper = m_prices.upper;

		m_prices.lower = TickMath.getSqrtRatioAtTick(m_range.lower);
		m_prices.upper = TickMath.getSqrtRatioAtTick(m_range.upper);

		emit LP_RecalculateTicks(
			price,
			oldThresholdLower, oldThresholdUpper,
			newThresholdLower, newThresholdUpper,
			oldRangeLower, oldRangeUpper,
			m_prices.lower, m_prices.upper
		);
	}

	function _mint() internal
	{
		(uint128 liquidityLower,,,,,,,) = POOL.ticks(m_range.lower);
		(uint128 liquidityUpper,,,,,,,) = POOL.ticks(m_range.upper);
		// Cast is safe because max(uint128, uint128) = uint128
		uint128 max = POOL.maxLiquidityPerTick() -
			uint128(Math.max(liquidityLower, liquidityUpper));

		require(max > 0, LP_ML(m_range.lower, m_range.upper));

		(uint160 price,,,,,,) = POOL.slot0();
		uint256 amount0 = TOKEN0.balanceOf(address(this));
		uint256 amount1 = TOKEN1.balanceOf(address(this));

		uint256 liquidity_ = LP3Math.mint(
			amount0,
			amount1,
			price,
			m_prices.lower,
			m_prices.upper
		);
		// Cast is safe because min(uint256, uint128) = uint128
		uint128 liquidity = uint128(Math.min(liquidity_, max));

		if (liquidity <= 0) {
			emit LP_Mint(0, 0, 0);
			return;
		}

		(uint256 amount0_, uint256 amount1_) = POOL.mint(
			address(this),
			m_range.lower,
			m_range.upper,
			liquidity,
			""
		);

		emit LP_Mint(amount0_, amount1_, liquidity);
	}

	function uniswapV3MintCallback(
		uint256 amount0,
		uint256 amount1,
		bytes calldata
	) external override
	{
		require(msg.sender == address(POOL), LP_MP(msg.sender));

		if (amount0 > 0) {
			require(
				TOKEN0.trySafeTransfer(msg.sender, amount0),
				LP_M0(amount0, amount1)
			);
		}
		if (amount1 > 0) {
			require(
				TOKEN1.trySafeTransfer(msg.sender, amount1),
				LP_M1(amount0, amount1)
			);
		}
	}
}
