// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.36;

import { Strings } from "std/contracts/utils/Strings.sol";
import { Script, console } from "std-ext/Script.sol";
import { ConfigUtils } from "./ConfigUtils.sol";

contract TornadoUtils is Script, ConfigUtils
{
	function tornadoCreateNote(
		uint256 seed,
		uint256 amount,
		uint32 index
	) internal returns (
		uint248 nullifier,
		uint248 secret,
		bytes32 commitment
	)
	{
		seed = ((seed ^ amount ^ block.chainid) << 32 | index) << 1;

		nullifier = uint248(uint256(keccak256(abi.encode(seed))));
		secret = uint248(uint256(keccak256(abi.encode(seed + 1))));

		string[] memory cmd = new string[](4);
		cmd[0] = "./scripts/utils/tornado.js";
		cmd[1] = "hash";
		cmd[2] = Strings.toHexString(abi.encodePacked(nullifier));
		cmd[3] = Strings.toHexString(abi.encodePacked(secret));
		/// forge-lint: disable-next-line(unsafe-cheatcode)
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
		uint256 sender,
		uint256 amount,
		bytes32 commitment
	) internal
	{
		ITornado tornado = _tornado(amount);
		ITornadoRouter router = ITornadoRouter(_chain().tornado);
		vm.broadcast(sender);
		router.deposit{ value: amount }(tornado, commitment, "");
	}

	function tornadoWithdraw(
		uint256 recipient,
		uint256 amount,
		uint248 nullifier,
		uint248 secret
	) internal
	{
		address recipientAddr = vm.addr(recipient);
		ITornado tornado = _tornado(amount);
		ITornadoRouter router = ITornadoRouter(_chain().tornado);

		_tornadoLogs(address(tornado));

		string[] memory cmd = new string[](7);
		cmd[0] = "./scripts/utils/tornado.js";
		cmd[1] = "proof";
		cmd[2] = Strings.toHexString(abi.encodePacked(nullifier));
		cmd[3] = Strings.toHexString(abi.encodePacked(secret));
		cmd[4] = _chain().name;
		cmd[5] = Strings.toHexString(address(tornado));
		cmd[6] = Strings.toHexString(recipientAddr);
		/// forge-lint: disable-next-line(unsafe-cheatcode)
		bytes memory result = vm.ffi(cmd);

		(bytes32 root, bytes32 nullifierHash, bytes memory proof) =
			abi.decode(result, (bytes32,bytes32,bytes));

		vm.broadcast(recipient);
		router.withdraw(
			tornado,
			proof,
			root,
			nullifierHash,
			payable(recipientAddr),
			payable(0),
			0,
			0
		);
	}

	function _tornadoLogs(address addr) internal
	{
		string[] memory cmd = new string[](7);
		cmd[0] = "cargo";
		cmd[1] = "run";
		cmd[2] = "-r";
		cmd[3] = "--";
		cmd[4] = "download";
		cmd[5] = _chain().name;  // TODO: concat name + ':' + addr
		cmd[6] = Strings.toHexString(addr);
		/// forge-lint: disable-next-line(unsafe-cheatcode)
		vm.ffi(cmd);
	}

	function _tornado(uint256 amount) private view returns (ITornado)
	{
		Tornado_[] storage tornados = _chain().tornados;
		uint256 len = tornados.length;
		for (uint256 i = 0; i < len; i++) {
			if (tornados[i].amount == amount) {
				return ITornado(tornados[i].addr);
			}
		}

		revert("Tornado not found");
	}
}

interface ITornado
{
	event Deposit(
		bytes32 indexed commitment,
		uint32 leafIndex,
		uint256 timestamp
	);

	event Withdrawal(
		address to,
		bytes32 nullifierHash,
		address indexed relayer,
		uint256 fee
	);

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
