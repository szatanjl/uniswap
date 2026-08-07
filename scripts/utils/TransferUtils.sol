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
		address token_ = address(0);
		if (!Strings.equal(tokenName, "ETH")) {
			token_ = address(token(tokenName));
		}

		address recipient = address(0);
		if (Strings.equal(recipientName, "WETH")) {
			recipient = address(token("WETH"));
			require(
				token_ == address(0) || token_ == recipient,
				string.concat("Cannot send ", tokenName, " to WETH")
			);
		} else {
			recipient = _recipient(recipientName, tokenName);
		}

		if (Strings.equal(tokenName, "ETH")) {
			vm.broadcast(sender);
			// slither-disable-next-line low-level-calls
			(bool result,) = recipient.call{ value: amount }("");
			require(result, "Transfer failed");
		} else if (Strings.equal(recipientName, "WETH")) {
			vm.broadcast(sender);
			IWETH(token_).withdraw(amount);
		} else {
			vm.broadcast(sender);
			SafeERC20.safeTransfer(IERC20(token_), recipient, amount);
		}
	}

	function transferAll(
		uint256 sender,
		string memory recipientName,
		string memory tokenName
	) internal
	{
		address addr = vm.addr(sender);
		uint256 amount = Strings.equal(tokenName, "ETH") ?
			addr.balance : token(tokenName).balanceOf(addr);

		return transfer(sender, recipientName, amount, tokenName);
	}
}

interface IWETH is IERC20
{
	function withdraw(uint256 amount) external;
}
