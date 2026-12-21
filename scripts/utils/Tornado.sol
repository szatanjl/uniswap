// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.27;

import { console } from "std-ext/console.sol";
import { Config, Strings } from "./Config.sol";

contract Tornado is Config
{

function tornadoCreateNote(
	string memory passphrase,
	uint256 amount,
	uint32 id
) internal returns (uint248 nullifier, uint248 secret, bytes32 commitment)
{
	uint256 seed = uint256(keccak256(bytes(passphrase)));
	seed = ((seed ^ amount ^ block.chainid) << 32 | id) << 1;
	nullifier = uint248(uint256(keccak256(abi.encode(seed))));
	secret = uint248(uint256(keccak256(abi.encode(seed + 1))));

	string[] memory cmd = new string[](4);
	cmd[0] = "target/release/cli";
	cmd[1] = "tornado-commitment";
	cmd[2] = Strings.toHexString(abi.encodePacked(nullifier));
	cmd[3] = Strings.toHexString(abi.encodePacked(secret));
	// forge-lint: disable-next-item(unsafe-cheatcode)
	commitment = bytes32(vm.ffi(cmd));

	console.log(
		"Tornado note: tornado-eth-%18e-%d-%s",
		amount,
		block.chainid,
		Strings.toHexString(abi.encodePacked(nullifier, secret))
	);
	console.log(
		"Tornado invoice: tornadoInvoice-eth-%18e-%d-%s",
		amount,
		block.chainid,
		Strings.toHexString(abi.encode(commitment))
	);
}

function tornadoDeposit(
	string memory senderName,
	uint256 amount,
	bytes32 commitment
) internal
{
	address sender = _account(senderName);
	address tornado = _tornado(amount);
	ITornadoRouter router = ITornadoRouter(_token("tornado.router"));

	vm.broadcast(sender);
	router.deposit{ value: amount }(ITornado(tornado), commitment, "");
}

function tornadoWithdraw(
	string memory recipientName,
	uint256 amount,
	uint248 nullifier,
	uint248 secret
) internal
{
	address recipient = _account(recipientName);
	address tornado = _tornado(amount);
	ITornadoRouter router = ITornadoRouter(_token("tornado.router"));

	string[] memory cmd = new string[](7);
	cmd[0] = "target/release/cli";
	cmd[1] = "tornado-proof";
	cmd[2] = Strings.toHexString(abi.encodePacked(nullifier));
	cmd[3] = Strings.toHexString(abi.encodePacked(secret));
	cmd[4] = vm.getChain(block.chainid).name;
	cmd[5] = Strings.toHexString(tornado);
	cmd[6] = Strings.toHexString(recipient);
	// forge-lint: disable-next-item(unsafe-cheatcode)
	bytes memory result = vm.ffi(cmd);

	(bytes32 root, bytes32 nullifierHash, bytes memory proof) =
		abi.decode(result, (bytes32,bytes32,bytes));

	vm.broadcast(recipient);
	router.withdraw(
		ITornado(tornado),
		proof,
		root,
		nullifierHash,
		payable(recipient),
		payable(0),
		0,
		0
	);
}

function tornadoWithdrawRelayer(
	string memory recipientName,
	uint248 nullifier,
	uint248 secret,
	string memory relayer,
	uint256 fee
) internal
{
	address recipient = _account(recipientName);
	address tornado = _token("tornado.01");

	string[] memory cmd = new string[](9);
	cmd[0] = "target/release/cli";
	cmd[1] = "tornado-withdraw-relayer";
	cmd[2] = Strings.toHexString(abi.encodePacked(nullifier));
	cmd[3] = Strings.toHexString(abi.encodePacked(secret));
	cmd[4] = vm.getChain(block.chainid).name;
	cmd[5] = Strings.toHexString(tornado);
	cmd[6] = Strings.toHexString(recipient);
	cmd[7] = relayer;
	cmd[8] = Strings.toString(fee);
	// forge-lint: disable-next-item(unsafe-cheatcode)
	bytes memory result = vm.ffi(cmd);

	console.log("Tornado withdraw status:", string(result));
}

function _tornado(uint256 amount) private view returns (address)
{
	if (amount == 0.1 ether) {
		return _token("tornado.01");
	} else if (amount == 1 ether) {
		return _token("tornado.1");
	} else if (amount == 10 ether) {
		return _token("tornado.10");
	} else if (amount == 100 ether) {
		return _token("tornado.100");
	} else {
		revert("Invalid tornado fee");
	}
}

}

interface ITornado
{

event Deposit(bytes32 indexed commitment, uint32 leafIndex, uint256 timestamp);

event Withdrawal(
	address to,
	bytes32 nullifierHash,
	address indexed relayer,
	uint256 fee
);

function denomination() external view returns (uint256);

function deposit(bytes32 commitment) external payable;

function withdraw(
	bytes calldata proof,
	bytes32 root,
	bytes32 nullifierHash,
	address payable recipient,
	address payable relayer,
	uint256 fee,
	uint256 refund
) external payable;

}

interface ITornadoRouter
{

event EncryptedNote(address indexed sender, bytes encryptedNote);

function deposit(
	ITornado tornado,
	bytes32 commitment,
	bytes calldata encryptedNote
) external payable;

function withdraw(
	ITornado tornado,
	bytes calldata proof,
	bytes32 root,
	bytes32 nullifierHash,
	address payable recipient,
	address payable relayer,
	uint256 fee,
	uint256 refund
) external payable;

}
