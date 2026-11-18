// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { Strings } from "std/contracts/utils/Strings.sol";
import { Script } from "std-ext/Script.sol";
import { IERC20, SafeERC20 } from "std/contracts/token/ERC20/utils/SafeERC20.sol";
import { ConfigUtils } from "./ConfigUtils.sol";

contract TransferUtils is Script, ConfigUtils
{
	function transfer(
		uint256 sender,
		string memory recipientName,
		uint256 amount,
		string memory tokenName
	) internal
	{
		address recipient = _recipient(recipientName, tokenName);

		if (Strings.equal(tokenName, "ETH")) {
			vm.broadcast(sender);
			// slither-disable-next-line low-level-calls
			(bool result,) = recipient.call{ value: amount }("");
			require(result, "ETH transfer failed");
		} else {
			IERC20 token_ = token(tokenName);
			vm.broadcast(sender);
			SafeERC20.safeTransfer(token_, recipient, amount);
		}
	}

	function transferAll(
		uint256 sender,
		string memory recipientName,
		string memory tokenName,
		uint256 gas
	) internal
	{
		address addr = vm.addr(sender);
		uint256 amount = Strings.equal(tokenName, "ETH") ?
			addr.balance - gas : token(tokenName).balanceOf(addr);

		return transfer(sender, recipientName, amount, tokenName);
	}

	function transferAll(
		uint256 sender,
		string memory recipientName,
		string memory tokenName
	) internal
	{
		uint256 gas = 0.000_000_1 ether;  // < 0.001 USD

		return transferAll(sender, recipientName, tokenName, gas);
	}
}
