// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.30;

import { BaseScript } from "./BaseScript.sol";

contract ServeScript is BaseScript
{
	function run() public
	{
		uint256 src = 0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80;
		uint256 admin = privkey("ADMIN");

		transfer(src, "ADMIN", 100 ether, "ETH");
		transfer(src, "RECIPIENT", 100 ether, "ETH");
		transfer(admin, "WETH", 30 ether, "ETH");
	}
}
