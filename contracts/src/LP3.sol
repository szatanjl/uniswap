// SPDX-License-Identifier: UNLICENSED
// forge-lint: disable-next-item(pragma-inconsistent)
pragma solidity ^0.8.27;

import { IERC20, SafeERC20 } from "std/contracts/token/ERC20/utils/SafeERC20.sol";
import { ReentrancyGuardTransient } from "std/contracts/utils/ReentrancyGuardTransient.sol";
import { IUniswapV3Pool } from "uniswap3/contracts/interfaces/IUniswapV3Pool.sol";
import { IUniswapV3MintCallback } from "uniswap3/contracts/interfaces/callback/IUniswapV3MintCallback.sol";
import { IUniswapV3SwapCallback } from "uniswap3/contracts/interfaces/callback/IUniswapV3SwapCallback.sol";
import { LP3Math, Math, TickMath } from "./LP3Math.sol";

contract LP3 is IUniswapV3SwapCallback, IUniswapV3MintCallback, ReentrancyGuardTransient
{

struct Prices {
	uint160 lower;
	uint160 upper;
}

struct Ticks {
	int24 lower;
	int24 upper;
}

struct Ratelimit {
	uint256 range;
	uint256 count;
}


error LP_CP();  // Config: invalid swap pool
error LP_CS();  // Config: invalid swap range
error LP_CR();  // Config: invalid mint range
error LP_CT();  // Config: invalid mint threshold
error LP_CL();  // Config: invalid ratelimit

error LP_KS();                              // Kill: swap failed
error LP_WE();                              // Withdraw: ETH withdraw failed

error LP_UA();                              // Safety: Unauthorized admin
error LP_UO();                              // Safety: Unauthorized operator
error LP_OV();                              // Safety: Uniswap3 overflow triggered - uniswap bug
error LP_RL(uint256 range, uint256 count);  // Safety: reallocates limit reached

// Burn: tokensOwed overflowed - uniswap bug
error LP_BA(
	uint256 burned0, uint256 burned1,
	uint128 collected0, uint128 collected1
);

error LP_SP(address sender);                    // Swap: callback not called by pool
error LP_SA(int256 amount0, int256 amount1);    // Swap: no money in exchange
error LP_S0(int256 amount0, int256 amount1);    // Swap: cannot transfer token0
error LP_S1(int256 amount0, int256 amount1);    // Swap: cannot transfer token1

error LP_ML(int24 tickLower, int24 tickUpper);  // Mint: cannot mint more liquidity
error LP_MP(address sender);                    // Mint: callback not called by pool
error LP_M0(uint256 amount0, uint256 amount1);  // Mint: cannot transfer token0
error LP_M1(uint256 amount0, uint256 amount1);  // Mint: cannot transfer token1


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

event LP_Reallocate(uint256 id, int256 normDiff);
event LP_Collect(uint256 id, int256 normDiff);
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


address public immutable ADMIN;
IUniswapV3Pool public immutable POOL;
IERC20 public immutable TOKEN0;
IERC20 public immutable TOKEN1;

// forge-lint: disable-start(mixed-case-variable)
address public OPERATOR     = address(0);
IUniswapV3Pool public SWAP_POOL;
uint160 public SWAP_RANGE   = 79247967079631601766367806747;  // 0.05%
int24 public MINT_RANGE     = 1397;  // 15%
int24 public MINT_THRESHOLD = 953;   // 10%
Ratelimit[] public RATELIMIT;

uint256 public m_events = 0;
Prices public m_prices;
Ticks public m_range;
Ticks public m_threshold;
uint256[] public m_timestamps;
// forge-lint: disable-end(mixed-case-variable)


// forge-lint: disable-next-item(custom-errors)
constructor(address pool_, address admin_)
{
	require(pool_ != address(0));
	require(admin_ != address(0));
	require(pool_ != admin_);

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

	ADMIN = admin_;
	POOL = pool;
	SWAP_POOL = pool;
	TOKEN0 = IERC20(pool.token0());
	TOKEN1 = IERC20(pool.token1());

	_recalculateTicks();

	RATELIMIT.push(Ratelimit({ range: 365 days, count: 400 }));
	RATELIMIT.push(Ratelimit({ range:  30 days, count:  60 }));
	RATELIMIT.push(Ratelimit({ range:   1 days, count:  10 }));
}

function state() public view returns (
	uint256 allNorm,
	uint256 all0,
	uint256 all1,
	uint256 free0,
	uint256 free1,
	uint160 price,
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

	(price,,,,,,) = POOL.slot0();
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

// Address zero is valid - it means disable operator
// forge-lint: disable-next-item(missing-zero-check)
// slither-disable-next-line missing-zero-check
function configOperator(address operator_) public admin
{
	emit LP_ConfigOperator(m_events++, operator_);

	OPERATOR = operator_;
}

function configSwap(address pool, uint64 range) public admin
{
	emit LP_ConfigSwap(m_events++, pool, range);

	SWAP_POOL = IUniswapV3Pool(pool);
	require(
		SWAP_POOL.token0() == address(TOKEN0) &&
		SWAP_POOL.token1() == address(TOKEN1),
		LP_CP()
	);

	SWAP_RANGE = LP3Math.sqrtRatio(range);
	require(SWAP_RANGE > (1 << 96), LP_CS());
}

function configMint(uint64 range, uint64 threshold) public operator
{
	emit LP_ConfigMint(m_events++, range, threshold);

	require(range >= threshold, LP_CR());

	if (range < type(uint64).max && threshold < type(uint64).max) {
		MINT_RANGE = TickMath.getTickAtSqrtRatio(LP3Math.sqrtRatio(range));
		MINT_THRESHOLD = TickMath.getTickAtSqrtRatio(LP3Math.sqrtRatio(threshold));
	} else {
		MINT_RANGE = TickMath.MAX_TICK * 2 + 1;
		MINT_THRESHOLD = TickMath.MAX_TICK * 2 + 1;
	}

	require(MINT_RANGE >= MINT_THRESHOLD, LP_CR());
	require(MINT_THRESHOLD > 1, LP_CT());
}

function configRatelimit(Ratelimit[] calldata ratelimit) public admin
{
	emit LP_ConfigRatelimit(m_events++, ratelimit);

	uint256 len = ratelimit.length;
	for (uint256 i = 1; i < len; i++) {
		require(
			ratelimit[i].range < ratelimit[i - 1].range &&
			ratelimit[i].count < ratelimit[i - 1].count,
			LP_CL()
		);
	}

	delete RATELIMIT;
	for (uint256 i = 0; i < len; i++) {
		RATELIMIT.push(ratelimit[i]);
	}
}


function kill(
	uint256 liquidity,
	bool zeroForOne,
	uint160 priceLimit
) public operator
{
	OPERATOR = address(0);

	_burn(liquidity);
	if (priceLimit > 0) {
		(bool swap, bool limit) =
			_trySwap(zeroForOne, type(uint256).max, priceLimit);
		require(swap && !limit, LP_KS());
	}

	emit LP_Kill(m_events++, liquidity, zeroForOne, priceLimit);
}

function withdraw(address token, uint256 amount) public admin
{
	if (token != address(0)) {
		SafeERC20.safeTransfer(IERC20(token), msg.sender, amount);
	} else {
		// forge-lint: disable-next-item(low-level-calls)
		// slither-disable-next-line low-level-calls
		(bool result,) = msg.sender.call{ value: amount }("");
		require(result, LP_WE());
	}

	emit LP_Withdraw(m_events++, token, amount);
}

function withdraw0(uint256 amount, uint160 priceLimit) public admin
{
	_burn(0);

	uint256 amount0 = TOKEN0.balanceOf(address(this));
	if (amount <= amount0) {
		SafeERC20.safeTransfer(TOKEN0, msg.sender, amount);
		emit LP_Withdraw0(m_events++, amount, amount, false, false, false);
		return;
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

	(bool swap, bool limit) = _trySwap(false, amountAs1, priceLimit);
	uint256 withdrawn = Math.min(amount, TOKEN0.balanceOf(address(this)));
	SafeERC20.safeTransfer(TOKEN0, msg.sender, withdrawn);

	emit LP_Withdraw0(m_events++, amount, withdrawn, burn, swap, limit);
}

function withdraw1(uint256 amount, uint160 priceLimit) public admin
{
	_burn(0);

	uint256 amount1 = TOKEN1.balanceOf(address(this));
	if (amount <= amount1) {
		SafeERC20.safeTransfer(TOKEN1, msg.sender, amount);
		emit LP_Withdraw1(m_events++, amount, amount, false, false, false);
		return;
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

	(bool swap, bool limit) = _trySwap(true, amountAs0, priceLimit);
	uint256 withdrawn = Math.min(amount, TOKEN1.balanceOf(address(this)));
	SafeERC20.safeTransfer(TOKEN1, msg.sender, withdrawn);

	emit LP_Withdraw1(m_events++, amount, withdrawn, burn, swap, limit);
}


function shouldReallocate() public view returns (bool, uint160)
{
	(,int24 tick,,,,,) = POOL.slot0();
	(uint160 price,,,,,,) = SWAP_POOL.slot0();
	bool res = tick < m_threshold.lower || tick > m_threshold.upper;

	return (res, price);
}

function reallocate(uint160 price) public operator
{
	int256 norm0 = _overflow();
	_ratelimit();
	_burn(type(uint256).max);
	_swap(price);
	_recalculateTicks();
	_mint();
	int256 norm1 = _overflow();

	emit LP_Reallocate(m_events++, norm1 - norm0);
}

function collect() public operator
{
	int256 norm0 = _overflow();
	_burn(0);
	_mint();
	int256 norm1 = _overflow();

	emit LP_Collect(m_events++, norm1 - norm0);
}


modifier admin()
{
	_admin();
	_;
}

modifier operator()
{
	_operator();
	_;
}

function _admin() private nonReentrant
{
	require(msg.sender == ADMIN, LP_UA());
}

function _operator() private nonReentrant
{
	require(
		msg.sender == ADMIN ||
		(msg.sender != address(0) && msg.sender == OPERATOR),
		LP_UO()
	);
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

function _overflow() internal view virtual returns (int256)
{
	uint256 max = type(uint128).max / 1024;
	(uint256 allNorm, uint256 all0, uint256 all1,,,,,,,,) = state();
	require(all0 < max && all1 < max, LP_OV());

	// Cast is safe because min(uint256, int256.max) fits in int256
	// forge-lint: disable-next-item(unsafe-typecast)
	return int256(Math.min(allNorm, uint256(type(int256).max)));
}

function _ratelimit() private
{
	for (uint256 i = 0; i < m_timestamps.length;) {
		if (block.timestamp >= m_timestamps[i] + RATELIMIT[0].range) {
			// forge-lint: disable-next-item(costly-loop)
			m_timestamps[i] = m_timestamps[m_timestamps.length - 1];
			m_timestamps.pop();
		} else {
			i++;
		}
	}

	uint256 rlen = RATELIMIT.length;
	uint256 tlen = m_timestamps.length;
	for (uint256 i = 0; i < rlen; i++) {
		uint256 count = 0;
		for (uint256 j = 0; j < tlen; j++) {
			if (block.timestamp < m_timestamps[j] + RATELIMIT[i].range) {
				count++;
			}
		}
		require(
			count < RATELIMIT[i].count,
			LP_RL(RATELIMIT[i].range, RATELIMIT[i].count)
		);
	}

	m_timestamps.push(block.timestamp);
}

function _burn(uint256 liquidity) internal
{
	(uint128 liquidity_,,) = _position();

	if (liquidity_ <= 0) {
		emit LP_Burn(m_events++, 0, 0, 0, 0, 0);
		return;
	}

	// Cast is safe because min(uint256, uint128) fits in uint128
	// forge-lint: disable-next-item(unsafe-typecast)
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

	emit LP_Burn(
		m_events++,
		liquidity_, burned0, burned1, collected0, collected1
	);
}

function _swap(uint160 price) internal
{
	uint256 amount0 = TOKEN0.balanceOf(address(this));
	uint256 amount1 = TOKEN1.balanceOf(address(this));

	(int256 amount, uint160 priceLimit) =
		LP3Math.swap(amount0, amount1, price, SWAP_RANGE);

	if (amount <= 0) {
		emit LP_Swap(m_events++, 0, 0, false);
		return;
	}

	(int256 amount0_, int256 amount1_) = SWAP_POOL.swap(
		address(this),
		priceLimit < price,
		amount,
		priceLimit,
		""
	);

	(uint160 price_,,,,,,) = SWAP_POOL.slot0();
	bool limit =
		(price_ > price && price_ >= priceLimit) ||
		(price_ < price && price_ <= priceLimit);

	emit LP_Swap(m_events++, amount0_, amount1_, limit);
}

function _trySwap(
	bool zeroForOne,
	uint256 amount,
	uint160 priceLimit
) internal returns (bool, bool)
{
	(uint160 price,,,,,,) = SWAP_POOL.slot0();
	uint256 max = zeroForOne ?
		TOKEN0.balanceOf(address(this)) :
		TOKEN1.balanceOf(address(this));
	// Cast is safe because int256.max fits in uint256
	// forge-lint: disable-next-item(unsafe-typecast)
	max = Math.min(max, uint256(type(int256).max));
	// Cast is safe because min(uint256, int256.max) fits in int256
	// forge-lint: disable-next-item(unsafe-typecast)
	int256 amount_ = int256(Math.min(amount, max));

	try SWAP_POOL.swap(address(this), zeroForOne, amount_, priceLimit, "")
		returns (int256 amount0, int256 amount1)
	{
		(uint160 price_,,,,,,) = SWAP_POOL.slot0();
		bool limit =
			(price_ > price && price_ >= priceLimit) ||
			(price_ < price && price_ <= priceLimit);

		emit LP_Swap(m_events++, amount0, amount1, limit);
		return (true, limit);
	} catch {
		return (false, false);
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
		m_events++,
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
	// Cast is safe because max(uint128, uint128) fits in uint128
	// forge-lint: disable-next-item(unsafe-typecast)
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
	// Cast is safe because min(uint256, uint128) fits in uint128
	// forge-lint: disable-next-item(unsafe-typecast)
	uint128 liquidity = uint128(Math.min(liquidity_, max));

	if (liquidity <= 0) {
		emit LP_Mint(m_events++, 0, 0, 0);
		return;
	}

	(uint256 amount0_, uint256 amount1_) = POOL.mint(
		address(this),
		m_range.lower,
		m_range.upper,
		liquidity,
		""
	);

	emit LP_Mint(m_events++, amount0_, amount1_, liquidity);
}

function uniswapV3SwapCallback(
	int256 amount0,
	int256 amount1,
	bytes calldata
) external override
{
	require(msg.sender == address(SWAP_POOL), LP_SP(msg.sender));
	require(amount0 < 0 || amount1 < 0, LP_SA(amount0, amount1));

	if (amount0 > 0) {
		// Cast is safe because amount0 > 0
		// forge-lint: disable-next-item(unsafe-typecast)
		uint256 amount0_ = uint256(amount0);
		require(
			SafeERC20.trySafeTransfer(TOKEN0, msg.sender, amount0_),
			LP_S0(amount0, amount1)
		);
	} else if (amount1 > 0) {
		// Cast is safe because amount1 > 0
		// forge-lint: disable-next-item(unsafe-typecast)
		uint256 amount1_ = uint256(amount1);
		require(
			SafeERC20.trySafeTransfer(TOKEN1, msg.sender, amount1_),
			LP_S1(amount0, amount1)
		);
	}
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
			SafeERC20.trySafeTransfer(TOKEN0, msg.sender, amount0),
			LP_M0(amount0, amount1)
		);
	}
	if (amount1 > 0) {
		require(
			SafeERC20.trySafeTransfer(TOKEN1, msg.sender, amount1),
			LP_M1(amount0, amount1)
		);
	}
}

}
