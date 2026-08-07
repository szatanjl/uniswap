// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { SafeCast } from "std/contracts/utils/math/SafeCast.sol";
import { Test } from "std-ext/Test.sol";
import { Pool3, Swap3, Swap3Wrapper } from "tests/helpers/Swap3Wrapper.sol";
import { Token } from "tests/helpers/Token.sol";

contract TestSwap3 is Test
{
	address constant FACTORY = 0x1F98431c8aD98523631AE4a59f267346ea31F984;
	address immutable ADMIN = vm.addr(1);
	Swap3Wrapper immutable SWAP;
	Token immutable TOKEN0;
	Token immutable TOKEN1;
	address immutable POOL;

	constructor()
	{
		vm.prank(ADMIN);
		SWAP = new Swap3Wrapper(FACTORY);

		TOKEN0 = new Token("TOKEN0");
		TOKEN1 = new Token("TOKEN1");

		POOL = SWAP.computeAddress(address(TOKEN0), address(TOKEN1), 100);
		deployCodeTo(
			"Swap3Wrapper.sol:Pool3",
			abi.encode(FACTORY, address(TOKEN0), address(TOKEN1), 100),
			POOL
		);

		vm.label(ADMIN, "ADMIN");
		vm.label(address(SWAP), "SWAP");
		vm.label(address(TOKEN0), "TOKEN0");
		vm.label(address(TOKEN1), "TOKEN1");
		vm.label(POOL, "POOL");
	}

	function testFuzz_transfer(uint256 amount0, uint256 amount1) public
	{
		require(TOKEN0.transfer(address(SWAP), amount0));
		require(TOKEN1.transfer(address(SWAP), amount1));

		uint256 amount0_ = TOKEN0.balanceOf(address(SWAP));
		uint256 amount1_ = TOKEN1.balanceOf(address(SWAP));

		assertEq(amount0_, amount0);
		assertEq(amount1_, amount1);
	}

	function testFuzz_withdraw(
		uint256 amount0,
		uint256 amount1,
		address recipient
	) public
	{
		vm.assume(recipient != address(0));
		vm.assume(recipient != address(this));
		vm.assume(recipient != address(SWAP));

		require(TOKEN0.transfer(address(SWAP), amount0));
		require(TOKEN1.transfer(address(SWAP), amount1));

		vm.prank(ADMIN);
		SWAP.withdraw(recipient, address(TOKEN0));
		vm.prank(ADMIN);
		SWAP.withdraw(recipient, address(TOKEN1));

		uint256 amount0_ = TOKEN0.balanceOf(recipient);
		uint256 amount1_ = TOKEN1.balanceOf(recipient);

		assertEq(amount0_, amount0);
		assertEq(amount1_, amount1);
	}

	function testFuzzRevert_withdraw(
		address caller,
		address recipient,
		address token
	) public
	{
		vm.assume(caller != ADMIN);

		vm.prank(caller);
		vm.expectRevert(bytes("SWS"));
		SWAP.withdraw(recipient, token);
	}

	function testFuzz_swap(
		uint248 amount0,
		uint248 amount1,
		address recipient,
		uint160 range
	) public
	{
		vm.assume(amount0 > 0);
		vm.assume(amount1 > 0);
		vm.assume(recipient != address(0));
		vm.assume(recipient != address(this));
		vm.assume(recipient != address(SWAP));
		vm.assume(recipient != POOL);
		vm.assume(range > (1 << 96));

		require(TOKEN0.transfer(POOL, uint256(type(int256).max)));
		require(TOKEN1.transfer(POOL, uint256(type(int256).max)));

		require(TOKEN1.transfer(address(SWAP), amount1));
		vm.prank(ADMIN);
		SWAP.swap(recipient, POOL, address(TOKEN0), range);

		require(TOKEN0.transfer(address(SWAP), amount0));
		vm.prank(ADMIN);
		SWAP.swap(recipient, POOL, address(TOKEN1), range);

		uint256 amount0_ = TOKEN0.balanceOf(recipient);
		uint256 amount1_ = TOKEN1.balanceOf(recipient);

		assertEq(amount0_, amount1);
		assertEq(amount1_, amount0);
	}

	function testFuzzRevert_swap(
		address caller,
		address recipient,
		address pool,
		address token,
		uint160 range
	) public
	{
		vm.assume(caller != ADMIN);
		vm.assume(range > (1 << 96));

		vm.prank(caller);
		vm.expectRevert(bytes("SSS"));
		SWAP.swap(recipient, pool, token, range);
	}

	function testFuzz_uniswapV3SwapCallback(
		uint256 amount0,
		uint256 amount1,
		int256 withdrawAmount0,
		int256 withdrawAmount1
	) public
	{
		vm.assume(withdrawAmount0 < 0 || withdrawAmount1 < 0);
		vm.assume(withdrawAmount0 < 0 || SafeCast.toUint256(withdrawAmount0) <= amount0);
		vm.assume(withdrawAmount1 < 0 || SafeCast.toUint256(withdrawAmount1) <= amount1);

		require(TOKEN0.transfer(address(SWAP), amount0));
		require(TOKEN1.transfer(address(SWAP), amount1));

		vm.prank(address(POOL));
		SWAP.uniswapV3SwapCallback(withdrawAmount0, withdrawAmount1, "");

		if (withdrawAmount0 >= 0) {
			assertEq(TOKEN0.balanceOf(address(SWAP)), amount0 - SafeCast.toUint256(withdrawAmount0));
			assertEq(TOKEN1.balanceOf(address(SWAP)), amount1);
			assertEq(TOKEN0.balanceOf(POOL), SafeCast.toUint256(withdrawAmount0));
			assertEq(TOKEN1.balanceOf(POOL), 0);
		}
		if (withdrawAmount1 >= 0) {
			assertEq(TOKEN0.balanceOf(address(SWAP)), amount0);
			assertEq(TOKEN1.balanceOf(address(SWAP)), amount1 - SafeCast.toUint256(withdrawAmount1));
			assertEq(TOKEN0.balanceOf(POOL), 0);
			assertEq(TOKEN1.balanceOf(POOL), SafeCast.toUint256(withdrawAmount1));
		}
	}

	function testRevert_uniswapV3SwapCallback_permissionsInvalidPool() public
	{
		Pool3 pool = new Pool3(FACTORY, address(TOKEN0), address(TOKEN1), 100);
		vm.prank(address(pool));
		vm.expectRevert(abi.encodeWithSelector(Swap3.SSP.selector, address(pool)));
		SWAP.uniswapV3SwapCallback(10, -25000, "");
	}

	function testFuzzRevert_uniswapV3SwapCallback_permissionsNonPool(
		address caller
	) public
	{
		vm.assume(caller != POOL);

		vm.prank(caller);
		vm.expectRevert();
		SWAP.uniswapV3SwapCallback(10, -25000, "");
	}

	function testFuzzRevert_uniswapV3SwapCallback_amounts(
		int256 amount0,
		int256 amount1
	) public
	{
		vm.assume(amount0 >= 0);
		vm.assume(amount1 >= 0);

		vm.prank(POOL);
		vm.expectRevert(abi.encodeWithSelector(
			Swap3.SSA.selector,
			amount0,
			amount1
		));
		SWAP.uniswapV3SwapCallback(amount0, amount1, "");
	}

	function testFuzzRevert_uniswapV3SwapCallback_transfers(
		uint256 amount0,
		uint256 amount1,
		int256 withdrawAmount0,
		int256 withdrawAmount1
	) public
	{
		vm.assume(withdrawAmount0 < 0 || withdrawAmount1 < 0);
		vm.assume(
			(withdrawAmount0 >= 0 && SafeCast.toUint256(withdrawAmount0) > amount0) ||
			(withdrawAmount1 >= 0 && SafeCast.toUint256(withdrawAmount1) > amount1)
		);

		require(TOKEN0.transfer(address(SWAP), amount0));
		require(TOKEN1.transfer(address(SWAP), amount1));

		vm.prank(POOL);
		if (withdrawAmount0 > 0) {
			vm.expectRevert(abi.encodeWithSelector(
				Swap3.SS0.selector,
				withdrawAmount0,
				withdrawAmount1
			));
		} else {
			vm.expectRevert(abi.encodeWithSelector(
				Swap3.SS1.selector,
				withdrawAmount0,
				withdrawAmount1
			));
		}
		SWAP.uniswapV3SwapCallback(withdrawAmount0, withdrawAmount1, "");
	}

	function test_computeAddress_ethereum() public view
	{
		address weth = 0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2;
		address usdc = 0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48;
		address usdt = 0xdAC17F958D2ee523a2206206994597C13D831ec7;

		assertEq(SWAP.computeAddress(usdc, weth, 100), 0xE0554a476A092703abdB3Ef35c80e0D76d32939F);
		assertEq(SWAP.computeAddress(usdc, weth, 500), 0x88e6A0c2dDD26FEEb64F039a2c41296FcB3f5640);
		assertEq(SWAP.computeAddress(usdc, weth, 3000), 0x8ad599c3A0ff1De082011EFDDc58f1908eb6e6D8);

		assertEq(SWAP.computeAddress(weth, usdt, 100), 0xc7bBeC68d12a0d1830360F8Ec58fA599bA1b0e9b);
		assertEq(SWAP.computeAddress(weth, usdt, 500), 0x11b815efB8f581194ae79006d24E0d814B7697F6);
		assertEq(SWAP.computeAddress(weth, usdt, 3000), 0x4e68Ccd3E89f51C3074ca5072bbAC773960dFa36);

		assertEq(SWAP.computeAddress(usdc, usdt, 100), 0x3416cF6C708Da44DB2624D63ea0AAef7113527C6);
	}

	function test_computeAddress_arbitrum() public view
	{
		address weth = 0x82aF49447D8a07e3bd95BD0d56f35241523fBab1;
		address usdc = 0xaf88d065e77c8cC2239327C5EDb3A432268e5831;
		address usdt = 0xFd086bC7CD5C481DCC9C85ebE478A1C0b69FCbb9;

		assertEq(SWAP.computeAddress(weth, usdc, 100), 0x6f38e884725a116C9C7fBF208e79FE8828a2595F);
		assertEq(SWAP.computeAddress(weth, usdc, 500), 0xC6962004f452bE9203591991D15f6b388e09E8D0);
		assertEq(SWAP.computeAddress(weth, usdc, 3000), 0xc473e2aEE3441BF9240Be85eb122aBB059A3B57c);

		assertEq(SWAP.computeAddress(weth, usdt, 500), 0x641C00A822e8b671738d32a431a4Fb6074E5c79d);
		assertEq(SWAP.computeAddress(weth, usdt, 3000), 0xc82819F72A9e77E2c0c3A69B3196478f44303cf4);

		assertEq(SWAP.computeAddress(usdc, usdt, 100), 0xbE3aD6a5669Dc0B8b12FeBC03608860C31E2eef6);
		assertEq(SWAP.computeAddress(usdc, usdt, 500), 0xbcE73c2e5A623054B0e8e2428E956f4b9d0412a5);
	}
}
