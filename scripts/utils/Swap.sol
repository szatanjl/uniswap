// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.27;

import { IERC20, SafeERC20 } from "std/contracts/token/ERC20/utils/SafeERC20.sol";
import { console } from "std-ext/console.sol";
import { IUniswapV3Pool } from "uniswap3/contracts/interfaces/IUniswapV3Pool.sol";
import { LP3Math, Math } from "src/LP3Math.sol";
import { Config, Strings } from "./Config.sol";

contract Swap is Config
{

function swap(
	string memory senderName,
	uint256 amount,
	string memory tokenInName,
	string memory tokenOutName,
	uint24 fee,
	uint256 limit
) internal
{
	address sender = _account(senderName);
	address tokenIn = _token(tokenInName);
	address tokenOut = _token(tokenOutName);
	require(tokenIn != tokenOut, "TokenIn must be different than TokenOut");

	IUniswapV3Pool pool = IUniswapV3Pool(_pool3(tokenIn, tokenOut, fee));
	(uint160 price,,,,,,) = pool.slot0();
	uint256 amountMin = tokenOut == pool.token0() ?
		LP3Math.as0(amount, price) : LP3Math.as1(amount, price);
	amountMin = Math.mulDiv(amountMin, 1 ether - limit, 1 ether);

	address router = _token("uniswap3.router");
	IV3SwapRouter.ExactInputSingleParams memory params =
		IV3SwapRouter.ExactInputSingleParams({
			tokenIn: tokenIn,
			tokenOut: tokenOut,
			fee: fee,
			recipient: sender,
			amountIn: amount,
			amountOutMinimum: amountMin,
			sqrtPriceLimitX96: 0
		});

	vm.broadcast(sender);
	SafeERC20.forceApprove(IERC20(tokenIn), router, amount);
	vm.broadcast(sender);
	uint256 amountOut = IV3SwapRouter(router).exactInputSingle(params);

	console.log(
		string.concat("SWAP ", tokenInName, " -> ", tokenOutName, ":"),
		amount, amountOut
	);

	uint256 allowance = IERC20(tokenIn).allowance(sender, router);
	if (allowance > 0) {
		console.log("WARN: SWAP allowance greater than zero", allowance);
		vm.broadcast(sender);
		SafeERC20.forceApprove(IERC20(tokenIn), router, 0);
	}
}

function swap(
	string memory sender,
	uint256 amount,
	string memory tokenIn,
	string memory tokenOut,
	uint24 fee
) internal
{
	uint256 limit = uint256(fee) * 1e12 + 0.0005 ether;
	return swap(sender, amount, tokenIn, tokenOut, fee, limit);
}

function swap(
	string memory senderName,
	uint256 amount,
	string memory tokenIn,
	string memory tokenOut
) internal
{
	address sender = _account(senderName);
	address weth = _token("WETH");

	if (Strings.equal(tokenIn, "ETH") &&
	    Strings.equal(tokenOut, "WETH")) {
		vm.broadcast(sender);
		// forge-lint: disable-next-item(low-level-calls)
		// slither-disable-next-line low-level-calls
		(bool result,) = weth.call{ value: amount }("");
		require(result, "ETH -> WETH swap failed");
	} else if (Strings.equal(tokenIn, "WETH") &&
	           Strings.equal(tokenOut, "ETH")) {
		vm.broadcast(sender);
		IWETH(weth).withdraw(amount);
	} else {
		return swap(senderName, amount, tokenIn, tokenOut, 100);
	}
}

function swapAll(
	string memory sender,
	string memory tokenIn,
	string memory tokenOut,
	uint24 fee,
	uint256 limit
) internal
{
	uint256 amount = IERC20(_token(tokenIn)).balanceOf(_account(sender));
	return swap(sender, amount, tokenIn, tokenOut, fee, limit);
}

function swapAll(
	string memory sender,
	string memory tokenIn,
	string memory tokenOut,
	uint24 fee
) internal
{
	uint256 amount = IERC20(_token(tokenIn)).balanceOf(_account(sender));
	return swap(sender, amount, tokenIn, tokenOut, fee);
}

function swapAll(
	string memory sender,
	string memory tokenIn,
	string memory tokenOut
) internal
{
	uint256 amount = IERC20(_token(tokenIn)).balanceOf(_account(sender));
	return swap(sender, amount, tokenIn, tokenOut);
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
