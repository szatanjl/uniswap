// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.27;

import { Math } from "std/contracts/utils/math/Math.sol";
import { console } from "std-ext/console.sol";
import { Config, Strings } from "./Config.sol";

contract Bridge is Config
{

address constant BRIDGE_UNI  = 0x81014F44b0a345033bB2b3B21C7a1A308B35fEeA;
address constant BRIDGE_BASE = 0x3154Cf16ccdb4C6d922629664174b904d80F2C35;
address constant BRIDGE_ARB  = 0x4Dbd4fc535Ac27206064B68FfCf827b0A60BAB3f;

function bridge(
	string memory senderName,
	uint256 amount,
	string memory dst,
	uint256 limit
) internal
{
	address sender = _account(senderName);
	if (vm.getChainId() == 1) {
		return _native(sender, amount, dst);
	} else {
		return _stargate(sender, amount, dst, limit);
	}
}

function bridge(string memory sender, uint256 amount, string memory dst) internal
{
	return bridge(sender, amount, dst, 0.003 ether);
}

function _native(address sender, uint256 amount, string memory dst) private
{
	if (Strings.equal(dst, "unichain")) {
		vm.broadcast(sender);
		// forge-lint: disable-next-item(low-level-calls)
		// slither-disable-next-line low-level-calls
		(bool result,) = BRIDGE_UNI.call{ value: amount }("");
		require(result, "ETH -> UNI bridge failed");
	} else if (Strings.equal(dst, "base")) {
		vm.broadcast(sender);
		// forge-lint: disable-next-item(low-level-calls)
		// slither-disable-next-line low-level-calls
		(bool result,) = BRIDGE_BASE.call{ value: amount }("");
		require(result, "ETH -> BASE bridge failed");
	} else if (Strings.equal(dst, "arbitrum")) {
		vm.broadcast(sender);
		IArbBridge(BRIDGE_ARB).depositEth{ value: amount }();
	} else {
		revert("Cannot bridge: native");
	}
}

function _stargate(
	address sender,
	uint256 amount,
	string memory dst,
	uint256 limit
) private
{
	IStargate stargate = IStargate(_token("stargate.addr"));
	require(stargate.token() == address(0), "Cannot bridge: token");

	IStargate.Params memory params = IStargate.Params({
		dstEid: 0,
		to: bytes32(uint256(uint160(sender))),
		amount: amount,
		minAmount: amount,
		extraOptions: "",
		composeMsg: "",
		oftCmd: ""
	});
	IStargate.SendFee memory fee = IStargate.SendFee({ native: 0, token: 0 });

	{
		string memory key = string.concat(".external.", dst, ".stargate.id");
		params.dstEid = uint32(vm.parseTomlUint(_CONFIG, key));

		(
			IStargate.OFTLimit memory limit_,,
			IStargate.OFTReceipt memory receipt
		) = stargate.quoteOFT(params);
		require(
			amount >= limit_.min && amount <= limit_.max &&
			receipt.sent == amount,
			"Cannot bridge: quoteOft"
		);
		params.minAmount = receipt.recv;

		fee = stargate.quoteSend(params, false);
		require(fee.token == 0, "Cannot bridge: quoteSend");
		amount += fee.native;

		uint256 amountMin = Math.mulDiv(amount, 1 ether - limit, 1 ether);
		require(
			receipt.recv >= amountMin,
			"Cannot bridge: too little received"
		);
	}

	vm.broadcast(sender);
	(IStargate.SendReceipt memory send, IStargate.OFTReceipt memory oft) =
		stargate.send{ value: amount }(params, fee, sender);

	string memory src = vm.getChain(vm.getChainId()).name;
	console.log(string.concat("BRIDGE ", src, " -> ", dst, ":"),
		amount, oft.recv, Strings.toHexString(uint256(send.guid)));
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
