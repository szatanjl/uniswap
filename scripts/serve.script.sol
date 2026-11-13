// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { Script, console } from "std-ext/Script.sol";
import { ConfigUtils } from "./utils/ConfigUtils.sol";
import { LiquidityProvider3, LiquidityProvider3Utils } from "./utils/LiquidityProvider3Utils.sol";
import { SwapUtils } from "./utils/SwapUtils.sol";
import { IERC20, TransferUtils } from "./utils/TransferUtils.sol";

contract ServeScript is Script, ConfigUtils, SwapUtils, TransferUtils, LiquidityProvider3Utils
{
	function run() public
	{
		IERC20 weth = IERC20(0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2);

		uint256 src = 0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80;
		uint256 admin = privkey("ADMIN");
		uint256 recipient = privkey("RECIPIENT");

		transfer(src, "ADMIN", 100 ether, "ETH");
		transfer(src, "RECIPIENT", 100 ether, "ETH");
		transfer(admin, "WETH", 30 ether, "ETH");

		LiquidityProvider3 lpUsdc = deployLp3(admin, "ETH", "USDC", 500);
		LiquidityProvider3 lpUsdt = deployLp3(admin, "ETH", "USDT", 500);

		vm.broadcast(admin);
		require(weth.transfer(address(lpUsdc), 10 ether));
		vm.broadcast(admin);
		require(weth.transfer(address(lpUsdt), 10 ether));

		vm.broadcast(admin);
		lpUsdc.configure(type(uint64).max, 150000, 100000);
		vm.broadcast(admin);
		lpUsdt.configure(type(uint64).max, 150000, 100000);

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

		vm.broadcast(admin);
		lpUsdc.configure(500, 150000, 100000);
		vm.broadcast(admin);
		lpUsdt.configure(500, 150000, 100000);

		transfer(recipient, "ADMIN", 1e10, "USDC");
		transfer(recipient, "ADMIN", 1e10, "USDT");

		console.log("ETH_USDC:", address(lpUsdc));
		console.log("ETH_USDT:", address(lpUsdt));
	}
}
