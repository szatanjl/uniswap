// SPDX-License-Identifier: UNLICENSED
pragma solidity >=0.7.0;

import { IERC20 } from "std/contracts/token/ERC20/IERC20.sol";

interface IWETH is IERC20
{
	function withdraw(uint256 amount) external;
}
