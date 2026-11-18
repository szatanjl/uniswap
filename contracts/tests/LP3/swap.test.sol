// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.27;

import { console } from "std-ext/console.sol";
import { LP3, LP3Math, LP3Test, TickMath } from "./LP3Test.sol";

contract TestLP3 is LP3Test
{

uint256 constant MAX_DIFF_ABS_1 = 89_085;
uint256 constant MAX_DIFF_REL_1 = 0.00046e18;

uint256 constant MAX_DIFF_ABS_10 = 1_332_861;
uint256 constant MAX_DIFF_REL_10 = 0.001e18;

uint256 constant MAX_DIFF_ABS_60 = 21_740_695;
uint256 constant MAX_DIFF_REL_60 = 0.0036e18;

function test_swap() public
{
	testFuzz_swap(
		697668552136986127663674019,
		2431587198987,
		1433383
	);
	testFuzz_swap(
		2356971773212502973491961173964367370,
		317355030657083007317815,
		340282366920938463463374607431768211455
	);
	testFuzz_swap(
		8706562729674336314787402826,
		211721021521,
		1700
	);
	testFuzz_swap(
		217747486243061722475419,
		324506963917441395184,
		1651013
	);
	testFuzz_swap(
		59519445711790807352008983,
		20933025004524856,
		24
	);
	testFuzz_swap(
		37295398194676659612833584,
		1691585229682,
		13253751172
	);
}

function testFuzz_swap(uint160 price, uint128 amount0, uint128 amount1) public
{
	vm.assume(price > TickMath.MIN_SQRT_RATIO + 1);
	vm.assume(price < TickMath.MAX_SQRT_RATIO - 1);

	_setUp(price, amount0, amount1);

	try LP.swap(price) {
	} catch (bytes memory err) {
		// forge-lint: disable-next-item(unsafe-typecast)
		vm.assume(bytes4(err) != LP3.LP_SA.selector);
		fail("LP.swap() reverted");
	}

	uint160 price_ = POOL.price();
	uint160 min = LP3Math.priceLimit1(price, LP.SWAP_RANGE());
	uint160 max = LP3Math.priceLimit0(price, LP.SWAP_RANGE());
	vm.assume(price_ > min && price_ < max);

	(uint256 amount0_, uint256 amount1_) = LP.balance();
	uint256 amount0As1 = LP3Math.as1(amount0_, price_);
	uint256 amount1As0 = LP3Math.as0(amount1_, price_);
	uint256 diff0 = amount0_ > amount1As0 ?
		amount0_ - amount1As0 :
		amount1As0 - amount0_;
	uint256 diff1 = amount1_ > amount0As1 ?
		amount1_ - amount0As1 :
		amount0As1 - amount1_;

	uint256 maxDiffAbs = MAX_DIFF_ABS_1;
	uint256 maxDiffRel = MAX_DIFF_REL_1;
	if (LP.POOL().tickSpacing() == 10) {
		maxDiffAbs = MAX_DIFF_ABS_10;
		maxDiffRel = MAX_DIFF_REL_10;
	} else if (LP.POOL().tickSpacing() == 60) {
		maxDiffAbs = MAX_DIFF_ABS_60;
		maxDiffRel = MAX_DIFF_REL_60;
	}

	if (diff0 > maxDiffAbs && diff1 > maxDiffAbs) {
		console.log("SPACING", LP.POOL().tickSpacing());
		console.log("AMOUNT0", amount0_, amount0As1, diff0);
		console.log("AMOUNT1", amount1As0, amount1_, diff1);

		assertApproxEqRel(amount0_, amount1As0, maxDiffRel);
		assertApproxEqRel(amount1_, amount0As1, maxDiffRel);
	}
}

function testFuzz_uniswapV3SwapCallback(
	uint160 price,
	uint256 amount0,
	uint256 amount1,
	int256 withdrawAmount0,
	int256 withdrawAmount1
) public
{
	vm.assume(withdrawAmount0 < 0 || withdrawAmount1 < 0);
	// Cast is safe because withdrawAmount0 >= 0
	// forge-lint: disable-next-item(unsafe-typecast)
	vm.assume(withdrawAmount0 < 0 || uint256(withdrawAmount0) <= amount0);
	// Cast is safe because withdrawAmount1 >= 0
	// forge-lint: disable-next-item(unsafe-typecast)
	vm.assume(withdrawAmount1 < 0 || uint256(withdrawAmount1) <= amount1);

	_setUp(price, amount0, amount1);

	(uint256 poolAmount0, uint256 poolAmount1) = POOL.balance();

	vm.prank(address(LP.POOL()));
	LP.uniswapV3SwapCallback(withdrawAmount0, withdrawAmount1, "");

	// Casts are safe because withdrawAmount0 > 0
	// forge-lint: disable-next-item(unsafe-typecast)
	if (withdrawAmount0 > 0) {
		amount0 -= uint256(withdrawAmount0);
		poolAmount0 += uint256(withdrawAmount0);
	}
	// Casts are safe because withdrawAmount1 > 0
	// forge-lint: disable-next-item(unsafe-typecast)
	if (withdrawAmount1 > 0) {
		amount1 -= uint256(withdrawAmount1);
		poolAmount1 += uint256(withdrawAmount1);
	}

	(uint256 amount0_, uint256 amount1_) = LP.balance();
	assertEq(amount0_, amount0);
	assertEq(amount1_, amount1);

	(uint256 poolAmount0_, uint256 poolAmount1_) = POOL.balance();
	assertEq(poolAmount0_, poolAmount0);
	assertEq(poolAmount1_, poolAmount1);
}

function testFuzzRevert_uniswapV3SwapCallback_permissions(address sender) public
{
	vm.assume(sender != address(LP.POOL()));

	vm.prank(sender);
	vm.expectRevert(abi.encodeWithSelector(LP3.LP_SP.selector, sender));
	LP.uniswapV3SwapCallback(10, -25000, "");
}

function testFuzzRevert_uniswapV3SwapCallback_amounts(
	int256 amount0,
	int256 amount1
) public
{
	vm.assume(amount0 >= 0);
	vm.assume(amount1 >= 0);

	vm.prank(address(LP.POOL()));
	vm.expectRevert(abi.encodeWithSelector(
		LP3.LP_SA.selector,
		amount0,
		amount1
	));
	LP.uniswapV3SwapCallback(amount0, amount1, "");
}

function testFuzzRevert_uniswapV3SwapCallback_transfers(
	uint256 amount0,
	uint256 amount1,
	int256 withdrawAmount0,
	int256 withdrawAmount1
) public
{
	vm.assume(withdrawAmount0 < 0 || withdrawAmount1 < 0);
	// Casts are safe because withdrawAmount0 >= 0 && withdrawAmount1 >= 0
	// forge-lint: disable-next-item(unsafe-typecast)
	vm.assume(
		(withdrawAmount0 >= 0 && uint256(withdrawAmount0) > amount0) ||
		(withdrawAmount1 >= 0 && uint256(withdrawAmount1) > amount1)
	);

	POOL.transfer(address(LP), amount0, amount1);

	vm.prank(address(LP.POOL()));
	if (withdrawAmount0 > 0) {
		vm.expectRevert(abi.encodeWithSelector(
			LP3.LP_S0.selector,
			withdrawAmount0,
			withdrawAmount1
		));
	} else {
		vm.expectRevert(abi.encodeWithSelector(
			LP3.LP_S1.selector,
			withdrawAmount0,
			withdrawAmount1
		));
	}
	LP.uniswapV3SwapCallback(withdrawAmount0, withdrawAmount1, "");
}

}
