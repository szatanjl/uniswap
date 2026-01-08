// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.30;

import { BaseScript, IERC20, LiquidityProvider, console } from "./BaseScript.sol";

contract ServeScript is BaseScript
{
	function run() public
	{
		IERC20 weth = IERC20(0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2);
		address poolUsdc = 0x8ad599c3A0ff1De082011EFDDc58f1908eb6e6D8;
		address poolUsdt = 0x4e68Ccd3E89f51C3074ca5072bbAC773960dFa36;

		uint256 src = 0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80;
		uint256 admin = privkey("ADMIN");
		uint256 recipient = privkey("RECIPIENT");

		transfer(src, "ADMIN", 100 ether, "ETH");
		transfer(src, "RECIPIENT", 100 ether, "ETH");
		transfer(admin, "WETH", 30 ether, "ETH");

		LiquidityProvider lpUsdc = deploy(admin, poolUsdc);
		LiquidityProvider lpUsdt = deploy(admin, poolUsdt);

		vm.broadcast(admin);
		require(weth.transfer(address(lpUsdc), 10 ether));
		vm.broadcast(admin);
		require(weth.transfer(address(lpUsdt), 10 ether));

		if (address(lpUsdc.TOKEN0()) != address(weth)) {
			vm.broadcast(recipient);
			require(lpUsdc.withdraw0(1e12));
		} else {
			vm.broadcast(recipient);
			require(lpUsdc.withdraw1(1e12));
		}

		if (address(lpUsdt.TOKEN0()) != address(weth)) {
			vm.broadcast(recipient);
			require(lpUsdt.withdraw0(1e12));
		} else {
			vm.broadcast(recipient);
			require(lpUsdt.withdraw1(1e12));
		}

		transfer(recipient, "ADMIN", 1e10, "USDC");
		transfer(recipient, "ADMIN", 1e10, "USDT");

		console.log("SWAP:", address(deploySwap(recipient)));
		console.log("ETH_USDC:", address(deploy(admin, poolUsdc)));
		console.log("ETH_USDT:", address(deploy(admin, poolUsdt)));
	}
}
