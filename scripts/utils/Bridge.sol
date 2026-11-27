// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.27;

import { Math } from "std/contracts/utils/math/Math.sol";
import { console } from "std-ext/console.sol";
import { Config, Strings } from "./Config.sol";

contract Bridge is Config
{

address constant BASE_BRIDGE = 0x3154Cf16ccdb4C6d922629664174b904d80F2C35;
IStargate constant BASE_STARGATE =
	IStargate(0xdc181Bd607330aeeBEF6ea62e03e5e1Fb4B6F7C7);

IArbBridge constant ARB_BRIDGE =
	IArbBridge(0x4Dbd4fc535Ac27206064B68FfCf827b0A60BAB3f);
IStargate constant ARB_STARGATE =
	IStargate(0xA45B5130f36CDcA45667738e2a258AB09f4A5f7F);

function bridgeToBase(string memory senderName, uint256 amount) internal
{
	require(block.chainid == 1);
	address sender = _account(senderName);
	vm.broadcast(sender);
	// forge-lint: disable-next-item(low-level-calls)
	// slither-disable-next-line low-level-calls
	(bool result,) = BASE_BRIDGE.call{ value: amount }("");
	require(result, "ETH -> BASE bridge failed");
}

function bridgeFromBase(
	string memory senderName,
	uint256 amount,
	uint256 limit
) internal
{
	require(block.chainid == 8453);
	address sender = _account(senderName);
	_stargate(BASE_STARGATE, sender, amount, limit);
}

function bridgeFromBase(string memory sender, uint256 amount) internal
{
	bridgeFromBase(sender, amount, 0.003 ether);
}

function bridgeToArb(string memory senderName, uint256 amount) internal
{
	require(block.chainid == 1);
	address sender = _account(senderName);
	vm.broadcast(sender);
	ARB_BRIDGE.depositEth{ value: amount }();
}

function bridgeFromArb(
	string memory senderName,
	uint256 amount,
	uint256 limit
) internal
{
	require(block.chainid == 42161);
	address sender = _account(senderName);
	_stargate(ARB_STARGATE, sender, amount, limit);
}

function bridgeFromArb(string memory sender, uint256 amount) internal
{
	bridgeFromArb(sender, amount, 0.003 ether);
}

function _stargate(
	IStargate stargate,
	address sender,
	uint256 amount,
	uint256 limit
) private
{
	require(stargate.token() == address(0), "Cannot bridge: token");

	IStargate.Params memory params = IStargate.Params({
		dstEid: 30101,
		to: bytes32(uint256(uint160(sender))),
		amount: amount,
		minAmount: amount,
		extraOptions: "",
		composeMsg: "",
		oftCmd: ""
	});

	(IStargate.OFTLimit memory limit_,, IStargate.OFTReceipt memory receipt) =
		stargate.quoteOFT(params);
	require(
		amount >= limit_.min && amount <= limit_.max && receipt.sent == amount,
		"Cannot bridge: quoteOft"
	);
	params.minAmount = receipt.recv;

	IStargate.SendFee memory fee = stargate.quoteSend(params, false);
	require(fee.token == 0, "Cannot bridge: quoteSend");
	amount += fee.native;

	uint256 amountMin = Math.mulDiv(amount, 1 ether - limit, 1 ether);
	require(receipt.recv >= amountMin, "Cannot bridge: too little received");

	vm.broadcast(sender);
	(IStargate.SendReceipt memory send, IStargate.OFTReceipt memory oft) =
		stargate.send{ value: amount }(params, fee, sender);

	console.log("BRIDGE:", amount, oft.recv, Strings.toHexString(uint256(send.guid)));
}

}

interface IArbBridge
{

function depositEth() external payable returns (uint256);

}

interface IStargate
{

struct Params {
	uint32 dstEid;
	bytes32 to;
	uint256 amount;
	uint256 minAmount;
	bytes extraOptions;
	bytes composeMsg;
	bytes oftCmd;
}

struct OFTLimit {
	uint256 min;
	uint256 max;
}

struct OFTFee {
	int256 fee;
	string description;
}

struct OFTReceipt {
	uint256 sent;
	uint256 recv;
}

struct SendFee {
	uint256 native;
	uint256 token;
}

struct SendReceipt {
	bytes32 guid;
	uint64 nonce;
	SendFee fee;
}

function token() external view returns (address);

function quoteOFT(Params calldata params) external view
	returns (OFTLimit memory, OFTFee[] memory, OFTReceipt memory);

function quoteSend(Params calldata params, bool payInToken) external view
	returns (SendFee memory);

function send(
	Params calldata params,
	SendFee calldata fee,
	address refundAddress
) external payable returns (SendReceipt memory, OFTReceipt memory);

}
