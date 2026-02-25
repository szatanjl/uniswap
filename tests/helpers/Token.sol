// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.20;

import { ERC20 } from "std/contracts/token/ERC20/ERC20.sol";

contract Token is ERC20
{
	constructor(string memory name) ERC20(name, name)
	{
		_mint(msg.sender, type(uint256).max);
	}
}
