// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.27;

import { IERC20, SafeERC20 } from "std/contracts/token/ERC20/utils/SafeERC20.sol";
import { Config, LP3, Strings } from "./Config.sol";

contract Transfer is Config
{

function transfer(
	string memory senderName,
	string memory recipientName,
	uint256 amount,
	string memory tokenName
) internal
{
	address sender = _account(senderName);

	address recipient = address(0);
	string memory key = string.concat(".external.accounts.", recipientName);
	try vm.parseTomlAddress(_CONFIG, key) returns (address account) {
		recipient = account;
	} catch {
		address lp = _lp3(recipientName);
		address token = _token(tokenName);
		if (token == address(LP3(lp).TOKEN0()) ||
		    token == address(LP3(lp).TOKEN1())) {
			recipient = lp;
		}
	}
	require(
		recipient != address(0),
		string.concat("Cannot transfer ", tokenName, " to ", recipientName)
	);

	if (Strings.equal(tokenName, "ETH")) {
		vm.broadcast(sender);
		// forge-lint: disable-next-item(low-level-calls)
		// slither-disable-next-line low-level-calls
		(bool result,) = recipient.call{ value: amount }("");
		require(result, "ETH transfer failed");
	} else {
		address token = _token(tokenName);
		vm.broadcast(sender);
		SafeERC20.safeTransfer(IERC20(token), recipient, amount);
	}
}

function transferAll(
	string memory senderName,
	string memory recipient,
	string memory token,
	uint256 gas
) internal
{
	address sender = _account(senderName);
	uint256 amount = Strings.equal(token, "ETH") ?
		(sender.balance - gas) :
		IERC20(_token(token)).balanceOf(sender);

	return transfer(senderName, recipient, amount, token);
}

function transferAll(
	string memory sender,
	string memory recipient,
	string memory token
) internal
{
	uint256 gas = 0.000_000_1 ether;  // < 0.001 USD
	return transferAll(sender, recipient, token, gas);
}

}
