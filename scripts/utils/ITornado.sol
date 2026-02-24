// SPDX-License-Identifier: UNLICENSED
pragma solidity >=0.7.0;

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
