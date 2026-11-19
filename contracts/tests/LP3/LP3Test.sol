// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.27;

import { Test } from "std-ext/Test.sol";
import { LP3Math, Math, TickMath } from "src/LP3Math.sol";
// forge-lint: disable-next-item(unused-import)
import { LP3, LP3Wrapper } from "tests/helpers/LP3Wrapper.sol";
import { Pool3 } from "tests/helpers/Pool3.sol";

contract LP3Test is Test
{

address immutable ADMIN = vm.addr(1);
address immutable OPERATOR = vm.addr(2);
address immutable FACTORY = deployCode("Pool3Factory.sol");

uint256 constant RANDOM_MINTS = 100;
uint256 constant RANDOM_SWAPS = 30;

// forge-lint: disable-start(mixed-case-variable)
Pool3 POOL;
LP3Wrapper LP;
// forge-lint: disable-end(mixed-case-variable)

function setUp() public
{
	_setUp(1 << 96, 10);

	vm.label(ADMIN, "ADMIN");
	vm.label(OPERATOR, "OPERATOR");

	targetContract(address(POOL));
	targetContract(address(LP));
	targetSender(ADMIN);
	targetSender(OPERATOR);
}

function _setUp(uint160 price, int24 spacing) internal
{
	require(spacing == 1 || spacing == 10 || spacing == 60 || spacing == 200);

	int24 lower = TickMath.MIN_TICK / spacing * spacing;
	int24 upper = TickMath.MAX_TICK / spacing * spacing + int8(spacing > 1 ? 1 : 0);

	vm.assume(price >= TickMath.getSqrtRatioAtTick(lower));
	vm.assume(price < TickMath.getSqrtRatioAtTick(upper));

	// Cast is safe because spacing >=1 && spacing <= 200
	// forge-lint: disable-next-item(unsafe-typecast)
	uint24 fee = spacing <= 1 ? 100 : uint24(spacing) * 50;
	POOL = new Pool3(FACTORY, fee, spacing, price);

	address pool_ = address(POOL.POOL());
	vm.prank(ADMIN);
	LP = new LP3Wrapper(pool_, ADMIN);
	vm.prank(ADMIN);
	LP.configureOperator(OPERATOR);

	vm.label(address(POOL), "POOL");
	vm.label(address(LP), "LP");
}

function _setUp(uint160 price, uint256 amount0, uint256 amount1) internal
{
	uint256 seed = price ^ amount0 ^ amount1;
	int24 spacing = int8(seed % 3 == 0 ? 1 : seed % 3 == 1 ? 10 : 60);

	_setUp(price, spacing);

	vm.pauseTracing();
	vm.pauseGasMetering();

	vm.setSeed(seed);

	uint128 max = POOL.maxLiquidityPerTick() - 1;

	if (seed % 2 != 0) {
		int24 lower = TickMath.MIN_TICK / spacing * spacing;
		int24 upper = TickMath.MAX_TICK / spacing * spacing;
		// Cast is safe because max is uint128
		// forge-lint: disable-next-item(unsafe-typecast)
		uint128 liquidity = uint128(vm.randomUint(0, max));
		POOL.mint(lower, upper, liquidity);
	}

	if (seed / 2 % 2 != 0) {
		int24 limit = TickMath.MAX_TICK / spacing - 1;
		for (uint256 i = 0; i < RANDOM_MINTS; i++) {
			// Cast is safe because limit is uint128
			// forge-lint: disable-next-item(unsafe-typecast)
			int24 lower = int24(_randomInt(limit)) * spacing;
			int24 upper = int24(_randomInt(limit)) * spacing;
			(lower, upper) = lower < upper ? (lower, upper) : (upper, lower);
			// Cast is safe because max is uint128
			// forge-lint: disable-next-item(unsafe-typecast)
			uint128 liquidity = uint128(vm.randomUint(0, max));

			if (lower < upper &&
			    POOL.liquidity(lower) <= 0 &&
			    POOL.liquidity(upper) <= 0) {
				POOL.mint(lower, upper, liquidity);
			}
		}
	}

	vm.assumeNoRevert();
	POOL.transfer(address(LP), amount0, amount1);

	vm.resumeGasMetering();
	vm.resumeTracing();
}

function _runSwaps() internal
{
	vm.pauseTracing();
	vm.pauseGasMetering();

	(uint256 amount0, uint256 amount1) = POOL.balance();
	uint256 amount = Math.min(LP3Math.as1(amount0, POOL.price()), amount1);

	for (uint256 i = 0; i < RANDOM_SWAPS; i++) {
		int256 amount_ = 0;
		for (uint256 j = 0; j < 16; j++) {
			// Cast is safe because uint256 / 16 fits in int256
			// forge-lint: disable-next-item(unsafe-typecast)
			amount_ += _randomInt(int256(amount / 16));
		}

		if (amount_ > 0) {
			try POOL.swap(false, amount_, TickMath.MAX_SQRT_RATIO - 1) {
			} catch {}
		} else if (amount_ < 0) {
			try POOL.swap(true, amount_, TickMath.MIN_SQRT_RATIO + 1) {
			} catch {}
		}
	}

	vm.resumeGasMetering();
	vm.resumeTracing();
}

function _randomInt(int256 limit) private view returns (int256)
{
	require(limit >= 0 && limit <= type(int256).max / 2);
	// Casts are safe because limit >= 0 && limit <= int256.max / 2
	// forge-lint: disable-next-item(unsafe-typecast)
	return int256(vm.randomUint(0, uint256(limit) * 2)) - limit;
}

}
