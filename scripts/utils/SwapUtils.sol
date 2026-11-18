// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.27;

import { Strings } from "std/contracts/utils/Strings.sol";
import { IERC20, SafeERC20 } from "std/contracts/token/ERC20/utils/SafeERC20.sol";
import { Script, console } from "std-ext/Script.sol";
import { IUniswapV3Pool } from "uniswap3/contracts/interfaces/IUniswapV3Pool.sol";
import { LP3Math, Math } from "src/LP3Math.sol";
import { ConfigUtils } from "./ConfigUtils.sol";

contract SwapUtils is Script, ConfigUtils
{
	function swap(
		uint256 sender,
		uint256 amount,
		string memory tokenInName,
		string memory tokenOutName,
		uint24 fee,
		uint256 limit
	) internal
	{
		address recipient = vm.addr(sender);
		address tokenIn = address(token(tokenInName));
		address tokenOut = address(token(tokenOutName));
		require(tokenIn != tokenOut, "TokenIn must be different than TokenOut");

		uint256 amountMin = type(uint256).max;
		{
			IUniswapV3Pool pool = IUniswapV3Pool(_pool(tokenIn, tokenOut, fee));
			(uint160 price,,,,,,) = pool.slot0();
			amountMin = (tokenIn == pool.token0()) ?
				LP3Math.as1(amount, price) :
				LP3Math.as0(amount, price);
			amountMin = Math.mulDiv(amountMin, 1 ether - limit, 1 ether);
		}

		address swap_ = _chain().swap;
		IV3SwapRouter.ExactInputSingleParams memory params =
			IV3SwapRouter.ExactInputSingleParams({
				tokenIn: tokenIn,
				tokenOut: tokenOut,
				fee: fee,
				recipient: recipient,
				amountIn: amount,
				amountOutMinimum: amountMin,
				sqrtPriceLimitX96: 0
			});

		vm.broadcast(sender);
		SafeERC20.forceApprove(IERC20(tokenIn), swap_, amount);

		vm.broadcast(sender);
		uint256 amountOut = IV3SwapRouter(swap_).exactInputSingle(params);

		uint256 allowance = IERC20(tokenIn).allowance(recipient, swap_);
		if (allowance > 0) {
			console.log("WARN: SWAP allowance greater than zero", allowance);
			vm.broadcast(sender);
			SafeERC20.forceApprove(IERC20(tokenIn), swap_, 0);
		}

		console.log(
			string.concat("SWAP ", tokenInName, " -> ", tokenOutName, ":"),
			amount, amountOut
		);
	}

	function swap(
		uint256 sender,
		uint256 amount,
		string memory tokenIn,
		string memory tokenOut,
		uint24 fee
	) internal
	{
		return swap(sender, amount, tokenIn, tokenOut, fee, 0.0005 ether);
	}

	function swap(
		uint256 sender,
		uint256 amount,
		string memory tokenIn,
		string memory tokenOut
	) internal
	{
		if (Strings.equal(tokenIn, "ETH") &&
		    Strings.equal(tokenOut, "WETH")) {
			address weth = address(token("WETH"));
			vm.broadcast(sender);
			// slither-disable-next-line low-level-calls
			(bool result,) = weth.call{ value: amount }("");
			require(result, "ETH -> WETH swap failed");
		} else if (Strings.equal(tokenIn, "WETH") &&
		           Strings.equal(tokenOut, "ETH")) {
			IWETH weth = IWETH(address(token("WETH")));
			vm.broadcast(sender);
			weth.withdraw(amount);
		} else {
			return swap(sender, amount, tokenIn, tokenOut, 100);
		}
	}

	function swapAll(
		uint256 sender,
		string memory tokenIn,
		string memory tokenOut,
		uint24 fee
	) internal
	{
		uint256 amount = token(tokenIn).balanceOf(vm.addr(sender));
		return swap(sender, amount, tokenIn, tokenOut, fee);
	}

	function swapAllWeth(uint256 sender) internal
	{
		uint256 amount = token("WETH").balanceOf(vm.addr(sender));
		return swap(sender, amount, "WETH", "ETH");
	}
}

interface IV3SwapRouter
{
	struct ExactInputSingleParams {
		address tokenIn;
		address tokenOut;
		uint24 fee;
		address recipient;
		uint256 amountIn;
		uint256 amountOutMinimum;
		uint160 sqrtPriceLimitX96;
	}

	function exactInputSingle(ExactInputSingleParams calldata params)
		external payable returns (uint256 amountOut);
}

interface IWETH
{
	function withdraw(uint256 amount) external;
}
