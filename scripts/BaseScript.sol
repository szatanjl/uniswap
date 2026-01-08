// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.30;

import { Strings } from "std/contracts/utils/Strings.sol";
import { Script, console } from "testing/Script.sol";
import { IERC20, LiquidityProvider, SafeERC20 } from "src/LiquidityProvider.sol";
import { Config } from "./Config.sol";

// slither-disable-start calls-loop,dead-code

contract BaseScript is Script, Config
{
	function state() internal view
	{
		console.log("--- ACCOUNTS");
		uint256 alen = ACCOUNTS.length;
		for (uint256 i = 0; i < alen; i++) {
			_state(ACCOUNTS[i]);
			console.log();
		}

		Contract_[] storage lps = chain().lps;
		console.log("--- LPS");
		uint256 llen = lps.length;
		for (uint256 i = 0; i < llen; i++) {
			_state(lps[i]);
			console.log();
		}
	}

	function chain() internal view returns (Chain_ storage)
	{
		uint256 len = CHAINS.length;
		for (uint256 i = 0; i < len; i++) {
			if (CHAINS[i].chainid == block.chainid) {
				return CHAINS[i];
			}
		}

		revert("Chain not found");
	}

	function lp(string memory name) internal view returns (LiquidityProvider)
	{
		Contract_[] storage lps = chain().lps;
		uint256 len = lps.length;
		for (uint256 i = 0; i < len; i++) {
			if (Strings.equal(lps[i].name, name)) {
				return LiquidityProvider(lps[i].addr);
			}
		}

		revert("LiquidityProvider not found");
	}

	function privkey(string memory name) internal returns (uint256)
	{
		uint256 len = ACCOUNTS.length;
		for (uint256 i = 0; i < len; i++) {
			if (Strings.equal(ACCOUNTS[i].name, name)) {
				string memory pass = vm.promptSecret(
					string.concat(name, " password")
				);

				bytes32 hash = ACCOUNTS[i].hash;
				if (hash != 0 && hash != sha256(bytes(pass))) {
					revert("Invalid password");
				}

				/// forge-lint: disable-next-line(unsafe-cheatcode)
				return vm.deriveKey(pass, 0);
			}
		}

		revert("Account not found");
	}

	// slither-disable-next-line cyclomatic-complexity
	function transfer(
		uint256 sender,
		string memory recipientName,
		uint256 amount,
		string memory tokenName
	) internal
	{
		address token = address(0);

		Contract_[] storage tokens = chain().tokens;

		if (!Strings.equal(tokenName, "ETH")) {
			uint256 len = tokens.length;
			for (uint256 i = 0; i < len; i++) {
				if (Strings.equal(tokens[i].name, tokenName)) {
					token = tokens[i].addr;
				}
			}

			require(token != address(0), "Token not found");
		}

		address recipient = address(0);
		address token0 = address(0);
		address token1 = address(0);

		Contract_[] storage lps = chain().lps;
		uint256 llen = lps.length;
		for (uint256 i = 0; i < llen; i++) {
			if (Strings.equal(lps[i].name, recipientName)) {
				recipient = lps[i].addr;
				token0 = address(LiquidityProvider(recipient).TOKEN0());
				token1 = address(LiquidityProvider(recipient).TOKEN1());
			}
		}

		uint256 alen = ACCOUNTS.length;
		for (uint256 i = 0; i < alen; i++) {
			if (Strings.equal(ACCOUNTS[i].name, recipientName)) {
				recipient = ACCOUNTS[i].addr;
				token0 = token;
				token1 = token;
			}
		}

		if (Strings.equal(recipientName, "WETH")) {
			uint256 len = tokens.length;
			for (uint256 i = 0; i < len; i++) {
				if (Strings.equal(tokens[i].name, "WETH")) {
					recipient = tokens[i].addr;
				}
			}
			token1 = recipient;
		}

		require(recipient != address(0), "Recipient not found");

		if (token != token0 && token != token1) {
			revert(string.concat(
				"Cannot send ", tokenName, " to ", recipientName
			));
		}

		if (Strings.equal(tokenName, "ETH")) {
			vm.broadcast(sender);
			// slither-disable-next-line low-level-calls
			(bool result,) = recipient.call{ value: amount }("");
			require(result, "Transfer failed");
		} else if (Strings.equal(recipientName, "WETH")) {
			vm.broadcast(sender);
			IWETH(token).withdraw(amount);
		} else {
			vm.broadcast(sender);
			SafeERC20.safeTransfer(IERC20(token), recipient, amount);
		}
	}

	function transferAll(
		uint256 sender,
		string memory recipientName,
		string memory tokenName
	) internal
	{
		address addr = vm.addr(sender);
		uint256 amount = 0;

		if (Strings.equal(tokenName, "ETH")) {
			amount = addr.balance;
		} else {
			Contract_[] storage tokens = chain().tokens;
			uint256 len = tokens.length;
			for (uint256 i = 0; i < len; i++) {
				if (Strings.equal(tokens[i].name, tokenName)) {
					amount = IERC20(tokens[i].addr).balanceOf(addr);
				}
			}
		}

		return transfer(sender, recipientName, amount, tokenName);
	}

	function deploy(
		uint256 admin,
		address pool
	) internal returns (LiquidityProvider)
	{
		address recipient = address(0);
		uint256 len = ACCOUNTS.length;
		for (uint256 i = 0; i < len; i++) {
			if (Strings.equal(ACCOUNTS[i].name, "RECIPIENT")) {
				recipient = ACCOUNTS[i].addr;
			}
		}

		require(recipient != address(0), "Recipient not found");

		vm.broadcast(admin);
		return new LiquidityProvider(pool, recipient);
	}

	function withdraw(
		uint256 recipient,
		string memory lpName,
		uint256 amount,
		string memory tokenName
	) internal
	{
		LiquidityProvider lp_ = lp(lpName);
		address token = address(0);

		Contract_[] storage tokens = chain().tokens;
		uint256 len = tokens.length;
		for (uint256 i = 0; i < len; i++) {
			if (Strings.equal(tokens[i].name, tokenName)) {
				token = tokens[i].addr;
			}
		}

		require(token != address(0), "Token not found");

		if (token == address(lp_.TOKEN0())) {
			vm.broadcast(recipient);
			require(lp_.withdraw0(amount), "Transfer failed");
		} else if (token == address(lp_.TOKEN1())) {
			vm.broadcast(recipient);
			require(lp_.withdraw1(amount), "Transfer failed");
		} else {
			revert("Invalid token");
		}
	}

	function _state(Account_ storage account) private view
	{
		console.log(account.name, "\t//", account.addr);
		console.log("     ETH\t", account.addr.balance);

		Contract_[] storage tokens = chain().tokens;
		uint256 len = tokens.length;
		for (uint256 i = 0; i < len; i++) {
			uint256 amount = IERC20(tokens[i].addr).balanceOf(account.addr);
			console.log("   ", tokens[i].name, "\t", amount);
		}
	}

	function _state(Contract_ storage lp_) private view
	{
		console.log(lp_.name, "\t//", lp_.addr);

		address token0 = address(LiquidityProvider(lp_.addr).TOKEN0());
		address token1 = address(LiquidityProvider(lp_.addr).TOKEN1());

		string memory token0Name = "ERROR";
		string memory token1Name = "ERROR";
		Contract_[] storage tokens = chain().tokens;
		uint256 len = tokens.length;
		for (uint256 i = 0; i < len; i++) {
			if (tokens[i].addr == token0) {
				token0Name = tokens[i].name;
			} else if (tokens[i].addr == token1) {
				token1Name = tokens[i].name;
			}
		}

		console.log("   ", token0Name, "\t", IERC20(token0).balanceOf(lp_.addr));
		console.log("   ", token1Name, "\t", IERC20(token1).balanceOf(lp_.addr));
	}
}

// slither-disable-end calls-loop,dead-code

interface IWETH
{
	function withdraw(uint256 amount) external;
}
