// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.30;

contract Config
{
	/// forge-lint: disable-start(pascal-case-struct)
	struct Account_
	{
		string name;
		address addr;
		bytes32 hash;
	}

	struct Contract_
	{
		string name;
		address addr;
	}

	struct Chain_
	{
		string name;
		uint256 chainid;
		Contract_[] tokens;
		Contract_[] lps;
	}
	/// forge-lint: disable-end(pascal-case-struct)

	/// forge-lint: disable-start(mixed-case-variable)
	Account_[] ACCOUNTS;
	Chain_[] CHAINS;
	/// forge-lint: disable-end(mixed-case-variable)

	constructor()
	{
		accounts();

		mainnet();
		arbitrum();
	}

	/// forge-lint: disable-start(named-struct-fields)
	function accounts() private
	{
		ACCOUNTS.push(Account_(
			"ADMIN",
			0x0000000000000000000000000000000000000000,
			""
		));
		ACCOUNTS.push(Account_(
			"RECIPIENT",
			0x0000000000000000000000000000000000000000,
			""
		));
	}

	function mainnet() private
	{
		Chain_ storage chain = CHAINS.push();
		chain.name = "mainnet";
		chain.chainid = 1;

		Contract_[] storage tokens = chain.tokens;
		tokens.push(Contract_("WETH", 0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2));
		tokens.push(Contract_("USDC", 0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48));
		tokens.push(Contract_("USDT", 0xdAC17F958D2ee523a2206206994597C13D831ec7));
	}

	function arbitrum() private
	{
		Chain_ storage chain = CHAINS.push();
		chain.name = "arbitrum";
		chain.chainid = 42161;

		Contract_[] storage tokens = chain.tokens;
		tokens.push(Contract_("WETH", 0x82aF49447D8a07e3bd95BD0d56f35241523fBab1));
		tokens.push(Contract_("USDC", 0xaf88d065e77c8cC2239327C5EDb3A432268e5831));
		tokens.push(Contract_("USDT", 0xFd086bC7CD5C481DCC9C85ebE478A1C0b69FCbb9));
	}
	/// forge-lint: disable-end(named-struct-fields)
}
