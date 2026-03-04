// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.33;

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

	struct Tornado_
	{
		uint256 amount;
		address addr;
	}

	struct Chain_
	{
		string name;
		uint256 chainid;

		Contract_[] tokens;

		address factory;
		Contract_[] pools;

		address tornado;
		Tornado_[] tornados;

		address swap;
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

		// TOKENS
		Contract_[] storage tokens = chain.tokens;
		tokens.push(Contract_("WETH", 0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2));
		tokens.push(Contract_("USDC", 0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48));
		tokens.push(Contract_("USDT", 0xdAC17F958D2ee523a2206206994597C13D831ec7));

		// POOLS
		chain.factory = 0x1F98431c8aD98523631AE4a59f267346ea31F984;
		Contract_[] storage pools = chain.pools;
		pools.push(Contract_("ETH_USDC_001", 0xE0554a476A092703abdB3Ef35c80e0D76d32939F));
		pools.push(Contract_("ETH_USDC_005", 0x88e6A0c2dDD26FEEb64F039a2c41296FcB3f5640));
		pools.push(Contract_("ETH_USDC_03", 0x8ad599c3A0ff1De082011EFDDc58f1908eb6e6D8));

		pools.push(Contract_("ETH_USDT_001", 0xc7bBeC68d12a0d1830360F8Ec58fA599bA1b0e9b));
		pools.push(Contract_("ETH_USDT_005", 0x11b815efB8f581194ae79006d24E0d814B7697F6));
		pools.push(Contract_("ETH_USDT_03", 0x4e68Ccd3E89f51C3074ca5072bbAC773960dFa36));

		pools.push(Contract_("USDC_USDT", 0x3416cF6C708Da44DB2624D63ea0AAef7113527C6));

		// TORNADOS
		chain.tornado = 0xd90e2f925DA726b50C4Ed8D0Fb90Ad053324F31b;
		Tornado_[] storage tornados = chain.tornados;
		tornados.push(Tornado_(0.1 ether, 0x12D66f87A04A9E220743712cE6d9bB1B5616B8Fc));
		tornados.push(Tornado_(1 ether, 0x47CE0C6eD5B0Ce3d3A51fdb1C52DC66a7c3c2936));
		tornados.push(Tornado_(10 ether, 0x910Cbd523D972eb0a6f4cAe4618aD62622b39DbF));
		tornados.push(Tornado_(100 ether, 0xA160cdAB225685dA1d56aa342Ad8841c3b53f291));

		// LPS
		chain.swap = address(0);
	}

	function arbitrum() private
	{
		Chain_ storage chain = CHAINS.push();
		chain.name = "arbitrum";
		chain.chainid = 42161;

		// TOKENS
		Contract_[] storage tokens = chain.tokens;
		tokens.push(Contract_("WETH", 0x82aF49447D8a07e3bd95BD0d56f35241523fBab1));
		tokens.push(Contract_("USDC", 0xaf88d065e77c8cC2239327C5EDb3A432268e5831));
		tokens.push(Contract_("USDT", 0xFd086bC7CD5C481DCC9C85ebE478A1C0b69FCbb9));

		// POOLS
		chain.factory = 0x1F98431c8aD98523631AE4a59f267346ea31F984;
		Contract_[] storage pools = chain.pools;
		pools.push(Contract_("ETH_USDC_001", 0x6f38e884725a116C9C7fBF208e79FE8828a2595F));
		pools.push(Contract_("ETH_USDC_005", 0xC6962004f452bE9203591991D15f6b388e09E8D0));
		pools.push(Contract_("ETH_USDC_03", 0xc473e2aEE3441BF9240Be85eb122aBB059A3B57c));

		pools.push(Contract_("ETH_USDT_005", 0x641C00A822e8b671738d32a431a4Fb6074E5c79d));
		pools.push(Contract_("ETH_USDT_03", 0xc82819F72A9e77E2c0c3A69B3196478f44303cf4));

		pools.push(Contract_("USDC_USDT_001", 0xbE3aD6a5669Dc0B8b12FeBC03608860C31E2eef6));
		pools.push(Contract_("USDC_USDT_005", 0xbcE73c2e5A623054B0e8e2428E956f4b9d0412a5));

		// TORNADOS
		chain.tornado = 0x0D5550d52428E7e3175bfc9550207e4ad3859b17;
		Tornado_[] storage tornados = chain.tornados;
		tornados.push(Tornado_(0.1 ether, 0x84443CFd09A48AF6eF360C6976C5392aC5023a1F));
		tornados.push(Tornado_(1 ether, 0xd47438C816c9E7f2E2888E060936a499Af9582b3));
		tornados.push(Tornado_(10 ether, 0x330bdFADE01eE9bF63C209Ee33102DD334618e0a));
		tornados.push(Tornado_(100 ether, 0x1E34A77868E19A6647b1f2F47B51ed72dEDE95DD));

		// LPS
		chain.swap = address(0);
	}
	/// forge-lint: disable-end(named-struct-fields)
}
