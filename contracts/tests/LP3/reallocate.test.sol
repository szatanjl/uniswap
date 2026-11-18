// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.24;

import { console } from "std-ext/console.sol";
import { LP3, LP3Math, LP3Test, TickMath } from "./LP3Test.sol";

contract TestLP3 is LP3Test
{

uint256 constant MAX_DIFF_ABS_1 = 78_812;
uint256 constant MAX_DIFF_REL_1 = 0.0002e18;

uint256 constant MAX_DIFF_ABS_10 = 793_324;
uint256 constant MAX_DIFF_REL_10 = 0.00066e18;

uint256 constant MAX_DIFF_ABS_60 = 7_750_990;
uint256 constant MAX_DIFF_REL_60 = 0.0029e18;

function test_reallocate_permissions() public
{
	_setUp(1 << 96, 10);

	vm.prank(OPERATOR);
	LP.reallocate(1 << 96);

	vm.prank(ADMIN);
	LP.configureOperator(address(0));

	vm.prank(OPERATOR);
	vm.expectRevert(LP3.LP_UO.selector);
	LP.reallocate(1 << 96);

	vm.prank(address(0));
	vm.expectRevert(LP3.LP_UO.selector);
	LP.reallocate(1 << 96);

	vm.prank(ADMIN);
	LP.configureOperator(address(1));

	vm.prank(OPERATOR);
	vm.expectRevert(LP3.LP_UO.selector);
	LP.reallocate(1 << 96);

	vm.prank(address(1));
	LP.reallocate(1 << 96);
}

function test_reallocate_ratelimit() public
{
	uint160 price = POOL.price();

	LP3.Ratelimit[] memory ratelimit = new LP3.Ratelimit[](2);
	ratelimit[0] = LP3.Ratelimit({ range: 2 minutes, count: 3 });
	ratelimit[1] = LP3.Ratelimit({ range: 1 minutes, count: 2 });
	vm.prank(ADMIN);
	LP.configureRatelimit(ratelimit);

	vm.prank(OPERATOR);
	LP.reallocate(price);
	vm.prank(OPERATOR);
	LP.reallocate(price);

	vm.prank(OPERATOR);
	vm.expectRevert(abi.encodeWithSelector(LP3.LP_RL.selector, 1 minutes, 2));
	LP.reallocate(price);

	skip(59 seconds);
	vm.prank(OPERATOR);
	vm.expectRevert(abi.encodeWithSelector(LP3.LP_RL.selector, 1 minutes, 2));
	LP.reallocate(price);

	skip(1 seconds);
	vm.prank(OPERATOR);
	LP.reallocate(price);

	vm.prank(OPERATOR);
	vm.expectRevert(abi.encodeWithSelector(LP3.LP_RL.selector, 2 minutes, 3));
	LP.reallocate(price);

	skip(1 minutes);
	vm.prank(OPERATOR);
	LP.reallocate(price);
}

function test_reallocate() public
{
	testFuzz_reallocate(
		73000242245799911360597527,
		38420988787,
		378339371
	);
	testFuzz_reallocate(
		437426641295353458204135500609799784444,
		530276543131,
		72342146835541504604516485494261524206
	);
	testFuzz_reallocate(
		1626623680561192868582241,
		1107892136358920895,
		0
	);
	testFuzz_reallocate(
		429013911868268145750838,
		44856059026936393563,
		2
	);
	testFuzz_reallocate(
		1269116503521619368125717223,
		8118798016845,
		1
	);
	testFuzz_reallocate(
		756845689342376647821,
		34439523173686315459245641,
		17150
	);
}

function testFuzz_reallocate(
	uint160 price,
	uint128 amount0,
	uint128 amount1
) public
{
	vm.assume(price > TickMath.MIN_SQRT_RATIO + 1);
	vm.assume(price < TickMath.MAX_SQRT_RATIO - 1);
	vm.assume(LP3Math.as1(amount0, price) < type(uint256).max / 2);
	vm.assume(LP3Math.as0(amount1, price) < type(uint256).max / 2);

	_setUp(price, amount0, amount1);

	uint256 amountAs0 = amount0 + LP3Math.as0(amount1, price);
	uint256 amountAs1 = LP3Math.as1(amount0, price) + amount1;

	vm.prank(OPERATOR);
	try LP.reallocate(price) {
	} catch (bytes memory err) {
		// forge-lint: disable-next-item(unsafe-typecast)
		vm.assume(bytes4(err) != LP3.LP_SA.selector);
		fail("LP.reallocate() reverted");
	}

	vm.expectRevert();
	LP.tryMint();

	uint256 amountAs0_ = 0;
	uint256 amountAs1_ = 0;
	{
		uint160 price_ = POOL.price();
		(uint160 lower, uint160 upper) = LP.m_prices();
		(uint256 amount0L, uint256 amount1L) =
			LP3Math.amounts(LP.liquidity(), price_, lower, upper);
		(uint256 amount0B, uint256 amount1B) = LP.balance();
		amountAs0_ =
			amount0L + LP3Math.as0(amount1L, price_) +
			amount0B + LP3Math.as0(amount1B, price_);
		amountAs1_ =
			LP3Math.as1(amount0L, price_) + amount1L +
			LP3Math.as1(amount0B, price_) + amount1B;
	}

	uint256 maxDiffAbs = MAX_DIFF_ABS_1;
	uint256 maxDiffRel = MAX_DIFF_REL_1;
	if (LP.POOL().tickSpacing() == 10) {
		maxDiffAbs = MAX_DIFF_ABS_10;
		maxDiffRel = MAX_DIFF_REL_10;
	} else if (LP.POOL().tickSpacing() == 60) {
		maxDiffAbs = MAX_DIFF_ABS_60;
		maxDiffRel = MAX_DIFF_REL_60;
	}

	if (amountAs0_ + maxDiffAbs < amountAs0 &&
	    amountAs1_ + maxDiffAbs < amountAs1) {
		console.log("SPACIN1", LP.POOL().tickSpacing());
		console.log("AMOUNT0", amountAs0_, amountAs0, amountAs0 - amountAs0_);
		console.log("AMOUNT1", amountAs1_, amountAs1, amountAs1 - amountAs1_);

		assertApproxEqRel(amountAs0_, amountAs0, maxDiffRel);
		assertApproxEqRel(amountAs1_, amountAs1, maxDiffRel);
	}

	uint128 liquidity = LP.liquidity();
	_runSwaps();
	assertEq(LP.liquidity(), liquidity);

	vm.assume(POOL.price() > TickMath.MIN_SQRT_RATIO + 1);
	vm.assume(POOL.price() < TickMath.MAX_SQRT_RATIO - 1);

	{
		uint160 price_ = POOL.price();
		(uint160 lower, uint160 upper) = LP.m_prices();
		(uint256 amount0L, uint256 amount1L) =
			LP3Math.amounts(LP.liquidity(), price_, lower, upper);
		(uint256 amount0B, uint256 amount1B) = LP.balance();
		amountAs0 =
			amount0L + LP3Math.as0(amount1L, price_) +
			amount0B + LP3Math.as0(amount1B, price_);
		amountAs1 =
			LP3Math.as1(amount0L, price_) + amount1L +
			LP3Math.as1(amount0B, price_) + amount1B;
	}

	price = POOL.price();
	vm.prank(OPERATOR);
	try LP.reallocate(price) {
	} catch (bytes memory err) {
		// forge-lint: disable-next-item(unsafe-typecast)
		vm.assume(bytes4(err) != LP3.LP_SA.selector);
		// forge-lint: disable-next-item(unsafe-typecast)
		vm.assume(bytes4(err) != LP3.LP_BA.selector);
		fail("LP.reallocate() reverted");
	}

	vm.expectRevert();
	LP.tryMint();

	{
		uint160 price_ = POOL.price();
		(uint160 lower, uint160 upper) = LP.m_prices();
		(uint256 amount0L, uint256 amount1L) =
			LP3Math.amounts(LP.liquidity(), price_, lower, upper);
		(uint256 amount0B, uint256 amount1B) = LP.balance();
		amountAs0_ =
			amount0L + LP3Math.as0(amount1L, price_) +
			amount0B + LP3Math.as0(amount1B, price_);
		amountAs1_ =
			LP3Math.as1(amount0L, price_) + amount1L +
			LP3Math.as1(amount0B, price_) + amount1B;
	}

	if (amountAs0_ + maxDiffAbs < amountAs0 &&
	    amountAs1_ + maxDiffAbs < amountAs1) {
		console.log("SPACIN2", LP.POOL().tickSpacing());
		console.log("AMOUNT0", amountAs0_, amountAs0, amountAs0 - amountAs0_);
		console.log("AMOUNT1", amountAs1_, amountAs1, amountAs1 - amountAs1_);

		assertApproxEqRel(amountAs0_, amountAs0, maxDiffRel);
		assertApproxEqRel(amountAs1_, amountAs1, maxDiffRel);
	}
}

function testFuzzRevert_reallocate(address sender) public
{
	vm.assume(sender != ADMIN && sender != OPERATOR);

	uint160 price = POOL.price();

	vm.prank(sender);
	vm.expectRevert(LP3.LP_UO.selector);
	LP.reallocate(price);
}

}
