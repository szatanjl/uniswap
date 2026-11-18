// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.20;

import { Math } from "std/contracts/utils/math/Math.sol";
import { SignedMath } from "std/contracts/utils/math/SignedMath.sol";
import { TickMath } from "./TickMath.sol";

library LP3Math
{

error LPM_TTL();  // tickRange:   tick too small
error LPM_TTU();  // tickRange:   tick too large
error LPM_TS();   // tickRange:   invalid spacing
error LPM_TRL();  // tickRange:   range too small
error LPM_TRU();  // tickRange:   range too large
error LPM_A();    // amounts:     invalid price
error LPM_L();    // liquidities: invalid price
error LPM_P0P();  // priceLimit0: invalid price
error LPM_P0R();  // priceLimit0: invalid range
error LPM_P1P();  // priceLimit1: invalid price
error LPM_P1R();  // priceLimit1: invalid range

function as0(uint256 amount, uint160 price) internal pure returns (uint256)
{
	(uint256 price2, uint8 shr) = _price2(price, price);
	return _satShlDiv(amount, 192 - shr, price2);
}

function as1(uint256 amount, uint160 price) internal pure returns (uint256)
{
	(uint256 price2, uint8 shr) = _price2(price, price);
	return _satMulShr(amount, price2, 192 - shr);
}

function sqrtRatio(uint64 ratio) internal pure returns (uint128)
{
	uint256 one = 1_000_000;
	// Cast is safe because sqrt(uint256) fits in uint128
	// forge-lint: disable-next-item(unsafe-typecast)
	return uint128(Math.sqrt(Math.mulDiv(ratio + one, 1 << 192, one)));
}

function tickRange(
	int24 tick,
	int24 spacing,
	int24 range
) internal pure returns (int24, int24)
{
	require(tick >= TickMath.MIN_TICK, LPM_TTL());
	require(tick <= TickMath.MAX_TICK, LPM_TTU());
	require(spacing != 0, LPM_TS());
	require(range >= 0, LPM_TRL());
	require(range <= TickMath.MAX_TICK * 2 + 1, LPM_TRU());

	int24 lower = _tickRound(tick - range, spacing, TickMath.MIN_TICK);
	int24 upper = _tickRound(tick + range, spacing, TickMath.MAX_TICK);

	return (lower, upper);
}

function _tickRound(
	int24 tick,
	int24 spacing,
	int24 shift
) internal pure returns (int24)
{
	// Cast is safe because tick >= MIN_TICK && tick <= MAX_TICK which are int24
	// forge-lint: disable-next-item(unsafe-typecast)
	tick = int24(SignedMath.min(
		SignedMath.max(tick, TickMath.MIN_TICK),
		TickMath.MAX_TICK
	));
	shift = shift / spacing * spacing;

	return (tick - shift) / spacing * spacing + shift;
}

function amounts(
	uint256 liquidity,
	uint160 priceCur,
	uint160 priceLower,
	uint160 priceUpper
) internal pure returns (uint256, uint256)
{
	require(priceLower < priceUpper, LPM_A());

	uint256 amount0 = 0;
	uint256 amount1 = 0;

	if (priceCur < priceUpper) {
		uint256 lower = Math.max(priceCur, priceLower);
		(uint256 price2, uint8 shr) = _price2(priceUpper, lower);
		amount0 = _satMulDiv(
			liquidity,
			(priceUpper - lower) << (96 - shr),
			price2
		);
	}

	if (priceCur > priceLower) {
		uint256 upper = Math.min(priceCur, priceUpper);
		amount1 = _satMulShr(liquidity, upper - priceLower, 96);
	}

	return (amount0, amount1);
}

function liquidities(
	uint256 amount0,
	uint256 amount1,
	uint160 priceCur,
	uint160 priceLower,
	uint160 priceUpper
) internal pure returns (uint256, uint256)
{
	require(priceLower < priceUpper, LPM_L());

	uint256 liquidity0 = type(uint256).max;
	uint256 liquidity1 = type(uint256).max;

	if (priceCur < priceUpper) {
		uint256 lower = Math.max(priceCur, priceLower);
		(uint256 price2, uint8 shr) = _price2(priceUpper, lower);
		liquidity0 = _satMulDiv(
			amount0,
			price2,
			(priceUpper - lower) << (96 - shr)
		);
	}

	if (priceCur > priceLower) {
		uint256 upper = Math.min(priceCur, priceUpper);
		liquidity1 = _satShlDiv(amount1, 96, upper - priceLower);
	}

	return (liquidity0, liquidity1);
}

function burn(
	uint256 amount1,
	uint160 priceCur,
	uint160 priceLower,
	uint160 priceUpper
) internal pure returns (uint256)
{
	uint256 min = 1;
	uint256 max = type(uint256).max;

	while (min < max) {
		uint256 liquidity = Math.average(min, max);
		(uint256 amount0_, uint256 amount1_) =
			amounts(liquidity, priceCur, priceLower, priceUpper);
		uint256 amount =
			Math.saturatingAdd(as1(amount0_, priceCur), amount1_);

		if (amount <= amount1) {
			min = liquidity + 1;
		} else {
			max = liquidity;
		}
	}

	return max;
}

function mint(
	uint256 amount0,
	uint256 amount1,
	uint160 priceCur,
	uint160 priceLower,
	uint160 priceUpper
) internal pure returns (uint256)
{
	(uint256 liquidity0, uint256 liquidity1) =
		liquidities(amount0, amount1, priceCur, priceLower, priceUpper);

	return Math.min(liquidity0, liquidity1);
}

function swap(
	uint256 amount0,
	uint256 amount1,
	uint160 price,
	uint160 range
) internal pure returns (int256, uint160)
{
	uint256 amount = 0;
	uint160 priceLimit = price;

	uint256 amount0As1 = as1(amount0, price);
	uint256 amount1As0 = as0(amount1, price);

	if (amount0 > amount1As0) {
		amount = amount0 - amount1As0;
		priceLimit = priceLimit1(price, range);
	} else if (amount1 > amount0As1) {
		amount = amount1 - amount0As1;
		priceLimit = priceLimit0(price, range);
	} else {
	}

	// Cast is safe because uint256 / 2 fits in int256
	// forge-lint: disable-next-item(unsafe-typecast)
	return (int256(amount / 2), priceLimit);
}

function priceLimit0(
	uint160 price,
	uint160 range
) internal pure returns (uint160)
{
	require(price < TickMath.MAX_SQRT_RATIO - 1, LPM_P0P());
	require(range > (1 << 96), LPM_P0R());

	uint256 limit = Math.mulShr(price, range, 96);
	limit = Math.max(limit, price + 1);

	// Cast is safe because <= MAX_SQRT_RATIO - 1 which is uint160
	// forge-lint: disable-next-item(unsafe-typecast)
	return uint160(Math.min(limit, TickMath.MAX_SQRT_RATIO - 1));
}

function priceLimit1(
	uint160 price,
	uint160 range
) internal pure returns (uint160)
{
	require(price > TickMath.MIN_SQRT_RATIO + 1, LPM_P1P());
	require(range > (1 << 96), LPM_P1R());

	uint256 limit = Math.mulDiv(price, 1 << 96, range);
	limit = Math.max(limit, TickMath.MIN_SQRT_RATIO + 1);

	// Cast is safe because <= price - 1 which is uint160
	// forge-lint: disable-next-item(unsafe-typecast)
	return uint160(Math.min(limit, price - 1));
}

function _price2(
	uint256 price1,
	uint256 price2
) internal pure returns (uint256, uint8)
{
	// Cast is safe because log2(uint160) * 2 + 1 - 255 <= 64
	// Function signature takes uint256 but in reality it is uint160
	// forge-lint: disable-next-item(unsafe-typecast)
	uint8 shr = uint8(Math.saturatingSub(
		Math.log2(price1) + Math.log2(price2) + 1,
		255
	));
	uint256 prod = Math.mulShr(price1, price2, shr);

	return (prod, shr);
}

function _satMulDiv(
	uint256 x,
	uint256 y,
	uint256 d
) internal pure returns (uint256)
{
	(uint256 high, uint256 low) = Math.mul512(x, y);
	return _satDiv512(high, low, d);
}

function _satMulShr(
	uint256 x,
	uint256 y,
	uint8 shr
) internal pure returns (uint256)
{
	(uint256 high, uint256 low) = Math.mul512(x, y);

	if ((high >> shr) > 0) {
		return type(uint256).max;
	}

	return (high << (256 - shr)) | (low >> shr);
}

function _satShlDiv(
	uint256 x,
	uint8 shl,
	uint256 d
) internal pure returns (uint256)
{
	uint256 high = x >> (256 - shl);
	uint256 low = x << shl;
	return _satDiv512(high, low, d);
}

function _satDiv512(
	uint256 high,
	uint256 low,
	uint256 denominator
) internal pure returns (uint256 result)
{
	if (high >= denominator) {
		return type(uint256).max;
	}

	if (high <= 0) {
		return low / denominator;
	}

	// forge-lint: disable-next-item(inline-assembly)
	// slither-disable-next-line assembly
	assembly ("memory-safe") {
		let remainder := mulmod(high, not(0), denominator)
		remainder := addmod(remainder, high, denominator)
		remainder := addmod(remainder, low, denominator)

		high := sub(high, gt(remainder, low))
		low := sub(low, remainder)

		let twos := and(denominator, sub(0, denominator))
		denominator := div(denominator, twos)

		low := div(low, twos)
		twos := add(div(sub(0, twos), twos), 1)
		low := or(low, mul(high, twos))

		// slither-disable-next-line incorrect-exp
		let inverse := xor(mul(3, denominator), 2)
		inverse := mul(inverse, sub(2, mul(denominator, inverse)))
		inverse := mul(inverse, sub(2, mul(denominator, inverse)))
		inverse := mul(inverse, sub(2, mul(denominator, inverse)))
		inverse := mul(inverse, sub(2, mul(denominator, inverse)))
		inverse := mul(inverse, sub(2, mul(denominator, inverse)))
		inverse := mul(inverse, sub(2, mul(denominator, inverse)))

		result := mul(low, inverse)
	}
}

}
