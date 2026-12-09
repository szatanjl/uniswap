// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.27;

import { Vm } from "std-ext/Vm.sol";
import { LP3Math, Math } from "src/LP3Math.sol";
import { Config, LP3 } from "./Config.sol";

contract LP3Utils is Config
{

function lp3deploy(string memory name) internal returns (LP3)
{
	address admin = _account("ADMIN");
	(address pool, bytes32 salt) = _pool3(name);

	vm.broadcast(admin);
	return new LP3{ salt: salt }(pool, admin);
}

function lp3withdraw(
	string memory name,
	uint256 amount,
	string memory tokenName,
	uint256 limit
) internal
{
	address admin = _account("ADMIN");
	LP3 lp = LP3(_lp3(name));
	address token = _token(tokenName);

	// Cast is safe because min(uint256, uint64.max) fits in uint64
	// forge-lint: disable-next-item(unsafe-typecast)
	uint64 ratio = uint64(Math.min(limit / 1e12, type(uint64).max));
	uint160 range = LP3Math.sqrtRatio(ratio);
	(uint160 price,,,,,,) = lp.POOL().slot0();

	if (token == address(lp.TOKEN0())) {
		uint160 priceLimit = LP3Math.priceLimit0(price, range);
		vm.broadcast(admin);
		lp.withdraw0(amount, priceLimit);
	} else if (token == address(lp.TOKEN1())) {
		uint160 priceLimit = LP3Math.priceLimit1(price, range);
		vm.broadcast(admin);
		lp.withdraw1(amount, priceLimit);
	} else {
		revert(string.concat("Cannot withdraw ", tokenName, " from ", name));
	}
}

function lp3withdraw(
	string memory name,
	uint256 amount,
	string memory tokenName
) internal
{
	return lp3withdraw(name, amount, tokenName, 0.0005 ether);
}

function lp3reallocate(string memory name) internal
{
	address admin = _account("ADMIN");
	LP3 lp = LP3(_lp3(name));
	(uint160 price,,,,,,) = lp.POOL().slot0();

	vm.recordLogs();
	vm.broadcast(admin);
	lp.reallocate(price);

	Vm.Log[] memory logs = vm.getRecordedLogs();
	uint256 i = 0;
	for (i = 0; i < logs.length; i++) {
		if (logs[i].emitter == address(lp) &&
		    logs[i].topics[0] == LP3.LP_Swap.selector) {
			break;
		}
	}
	require(i < logs.length, "Reallocate error: swap event not found");

	(,,,bool limit) = abi.decode(logs[i].data, (uint256,uint256,uint256,bool));
	require(!limit, "Reallocate error: swap limit hit");
}

}
