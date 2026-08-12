#![expect(
	clippy::missing_asserts_for_indexing,
	reason = "Generated code from solidity types",
)]

use alloy::sol;

sol!
{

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
}

}
