use alloy::primitives::{Address, address, b256};

use super::{Log, LogData, LogType, Tornado, Uniswap3};

const TORNADO: Address = address!("0x47CE0C6eD5B0Ce3d3A51fdb1C52DC66a7c3c2936");
const UNISWAP3: Address = address!("0x88e6A0c2dDD26FEEb64F039a2c41296FcB3f5640");

const LOG_DEPOSIT: &str = "2019-12-16T23:12:39 Deposit 0 0x0d1c2fcf7ad5f5accfa3fe116ece332103bd698a450151afccf36a14b51b08f2 0x0039F22efB07A647557C7C5d17854CFD6D489eF3 0x47CE0C6eD5B0Ce3d3A51fdb1C52DC66a7c3c2936 # 9117802 0xb867af7e9dd4da7f92c208a3f26e61418d923872bd0a874e3b6b0f576aea3779 0x88b566ff0fa434f377d9056f176f569b7f84ba69a137e6d3681352676d723897\n";
const LOG_WITHDRAWAL: &str = "2019-12-16T23:13:57 Withdrawal 0x2e5eff2e8dbfd43c2afbcc3f6caf1bb3530c57615ef38a21e6cd1c0f587b431d 0x0039F22efB07A647557C7C5d17854CFD6D489eF3 0x0F416BC2d310A1C32bC1081cf354c15FD10d4802 33000000000000000 # 9117808 0xa0ba757539cb2e6a0c06f600c0faa608229c30d95a504ea36b2fa3eee09fcaa1 0x38739268e95694b59bc0694ce7623479338937cd3baddf00729e38011af67725\n";

const LOG_INIT: &str = "2021-05-05T21:42:11 Init 1350174849792634181862360983626536 # 12376729 0x3496d03e6efd9a02417c713fa0de00915b78581a2eaf0e8b3fce435a96ab02c7 0x125e0b641d4a4b08806bf52c0c6757648c9963bcda8681e4f996f09e00d4c2cc\n";
const LOG_MINT: &str = "2021-05-05T21:42:11 Mint 191150 198080 345073104699360 # 12376729 0x3496d03e6efd9a02417c713fa0de00915b78581a2eaf0e8b3fce435a96ab02c7 0x125e0b641d4a4b08806bf52c0c6757648c9963bcda8681e4f996f09e00d4c2cc\n";
const LOG_SWAP1: &str = "2021-05-05T22:15:01 Swap -119744094 35000000000000000 1358206768703179146794161129278934 # 12376891 0x058801437bd761eb140351d50fd2f0ee6c6caf9a338e2eca80c28be59f54787e 0x0804ff007263a885191f23c808a9346e62d502a1fc23be82eb14052408d76ae2\n";
const LOG_SWAP2: &str = "2021-05-05T22:15:01 Swap -119744094 35000000000000000 1358206768703179146794161129278934 35000000000000001 # 12376891 0x058801437bd761eb140351d50fd2f0ee6c6caf9a338e2eca80c28be59f54787e 0x0804ff007263a885191f23c808a9346e62d502a1fc23be82eb14052408d76ae2\n";
const LOG_BURN: &str = "2021-05-05T22:27:41 Burn 191150 198080 310565794229424 # 12376958 0x5a5cfcf1e1afa590672bb030cfb5c9a51764f79cd6703c3ae211eea61ed94438 0x7258050fbb90fa41f73505c552a973113ffc87c67ddd19b37dff7adb6bded18e\n";
const LOG_FLASH: &str = "2023-11-02T10:25:23 Flash 282976 0 142 0 # 18483794 0xc35bc435b1d335ee750728ae13c162f36504cb94fa7d604f46effaa2da0c9054 0x2f3dee464524cffb927b964e653c88ff577c344b5594c6d80fdbfe9b96ae5cab\n";

fn log_data(s: &str) -> &str
{
	s.split_once(' ').unwrap().1.split_once(" # ").unwrap().0
}

#[test]
fn test_log_tornado_from_str()
{
	let res = log_data(LOG_DEPOSIT).parse();
	let Ok(Tornado::Deposit { index, commitment, from, to }) = res else {
		panic!("Parser failed: {:?}", res);
	};
	assert_eq!(index, 0);
	assert_eq!(commitment, b256!("0x0d1c2fcf7ad5f5accfa3fe116ece332103bd698a450151afccf36a14b51b08f2"));
	assert_eq!(from, address!("0x0039F22efB07A647557C7C5d17854CFD6D489eF3"));
	assert_eq!(to, address!("0x47CE0C6eD5B0Ce3d3A51fdb1C52DC66a7c3c2936"));

	let res = log_data(LOG_WITHDRAWAL).parse();
	let Ok(Tornado::Withdrawal { nullifier_hash, to, relayer, fee }) = res else {
		panic!("Parser failed: {:?}", res);
	};
	assert_eq!(nullifier_hash, b256!("0x2e5eff2e8dbfd43c2afbcc3f6caf1bb3530c57615ef38a21e6cd1c0f587b431d"));
	assert_eq!(to, address!("0x0039F22efB07A647557C7C5d17854CFD6D489eF3"));
	assert_eq!(relayer, address!("0x0F416BC2d310A1C32bC1081cf354c15FD10d4802"));
	assert_eq!(fee, 33_000_000_000_000_000_u64);
}

#[test]
fn test_log_uniswap3pool_from_str()
{
	let res = log_data(LOG_INIT).parse();
	let Ok(Uniswap3::Initialize { price }) = res else {
		panic!("Parser failed: {:?}", res);
	};
	assert_eq!(price, 1_350_174_849_792_634_181_862_360_983_626_536_u128);

	let res = log_data(LOG_MINT).parse();
	let Ok(Uniswap3::Mint { tick_lower, tick_upper, liquidity }) = res else {
		panic!("Parser failed: {:?}", res);
	};
	assert_eq!(tick_lower.as_i32(), 191_150_i32);
	assert_eq!(tick_upper.as_i32(), 198_080_i32);
	assert_eq!(liquidity, 345_073_104_699_360);

	let res = log_data(LOG_BURN).parse();
	let Ok(Uniswap3::Burn { tick_lower, tick_upper, liquidity }) = res else {
		panic!("Parser failed: {:?}", res);
	};
	assert_eq!(tick_lower.as_i32(), 191_150_i32);
	assert_eq!(tick_upper.as_i32(), 198_080_i32);
	assert_eq!(liquidity, 310_565_794_229_424);

	let res = log_data(LOG_SWAP1).parse();
	let Ok(Uniswap3::Swap { amount0, amount1, limit, input }) = res else {
		panic!("Parser failed: {:?}", res);
	};
	assert_eq!(amount0.as_i64(), -119_744_094);
	assert_eq!(amount1.as_i64(), 35_000_000_000_000_000);
	assert_eq!(limit, 1_358_206_768_703_179_146_794_161_129_278_934_u128);
	assert!(input.is_none());

	let res = log_data(LOG_SWAP2).parse();
	let Ok(Uniswap3::Swap { amount0, amount1, limit, input }) = res else {
		panic!("Parser failed: {:?}", res);
	};
	assert_eq!(amount0.as_i64(), -119_744_094);
	assert_eq!(amount1.as_i64(), 35_000_000_000_000_000);
	assert_eq!(limit, 1_358_206_768_703_179_146_794_161_129_278_934_u128);
	assert_eq!(input.unwrap().as_i64(), 35_000_000_000_000_001);

	let res = log_data(LOG_FLASH).parse();
	let Ok(Uniswap3::Flash { amount0, amount1, paid0, paid1 }) = res else {
		panic!("Parser failed: {:?}", res);
	};
	assert_eq!(amount0, 282_976);
	assert_eq!(amount1, 0);
	assert_eq!(paid0, 142);
	assert_eq!(paid1, 0);
}

#[test]
fn test_log_new()
{
	assert!(Log::new(
		TORNADO,
		LogType::Tornado,
		LOG_DEPOSIT.trim(),
	).is_none());

	assert!(Log::new(
		TORNADO,
		LogType::Tornado,
		&format!("{} xxx", LOG_DEPOSIT.trim()),
	).is_none());

	assert!(Log::new(
		TORNADO,
		LogType::Tornado,
		&format!("{}xxx", LOG_DEPOSIT),
	).is_none());

	assert!(Log::new(
		TORNADO,
		LogType::Tornado,
		&format!("\n{}", LOG_DEPOSIT),
	).is_none());
}

#[test]
fn test_log_new_tornado_deposit()
{
	let log = Log::new(TORNADO, LogType::Tornado, LOG_DEPOSIT).unwrap();
	assert_eq!(log.addr, TORNADO);
	assert_eq!(log.datetime, "2019-12-16T23:12:39".parse().unwrap());
	assert_eq!(log.block_number, 9_117_802);
	assert_eq!(log.block_hash, b256!("0xb867af7e9dd4da7f92c208a3f26e61418d923872bd0a874e3b6b0f576aea3779"));
	assert_eq!(log.tx_hash, b256!("0x88b566ff0fa434f377d9056f176f569b7f84ba69a137e6d3681352676d723897"));

	let LogData::Tornado(Tornado::Deposit {
		index, commitment, from, to,
	}) = log.data else {
		panic!("Parser failed: {:?}", log.data);
	};
	assert_eq!(index, 0);
	assert_eq!(commitment, b256!("0x0d1c2fcf7ad5f5accfa3fe116ece332103bd698a450151afccf36a14b51b08f2"));
	assert_eq!(from, address!("0x0039F22efB07A647557C7C5d17854CFD6D489eF3"));
	assert_eq!(to, address!("0x47CE0C6eD5B0Ce3d3A51fdb1C52DC66a7c3c2936"));
}

#[test]
fn test_log_new_tornado_withdrawal()
{
	let log = Log::new(TORNADO, LogType::Tornado, LOG_WITHDRAWAL).unwrap();
	assert_eq!(log.addr, TORNADO);
	assert_eq!(log.datetime, "2019-12-16T23:13:57".parse().unwrap());
	assert_eq!(log.block_number, 9_117_808);
	assert_eq!(log.block_hash, b256!("0xa0ba757539cb2e6a0c06f600c0faa608229c30d95a504ea36b2fa3eee09fcaa1"));
	assert_eq!(log.tx_hash, b256!("0x38739268e95694b59bc0694ce7623479338937cd3baddf00729e38011af67725"));

	let LogData::Tornado(Tornado::Withdrawal {
		nullifier_hash, to, relayer, fee,
	}) = log.data else {
		panic!("Parser failed: {:?}", log.data);
	};
	assert_eq!(nullifier_hash, b256!("0x2e5eff2e8dbfd43c2afbcc3f6caf1bb3530c57615ef38a21e6cd1c0f587b431d"));
	assert_eq!(to, address!("0x0039F22efB07A647557C7C5d17854CFD6D489eF3"));
	assert_eq!(relayer, address!("0x0F416BC2d310A1C32bC1081cf354c15FD10d4802"));
	assert_eq!(fee, 33_000_000_000_000_000_u64);
}

#[test]
fn test_log_new_uniswap3pool_init()
{
	let log = Log::new(UNISWAP3, LogType::Uniswap3, LOG_INIT).unwrap();
	assert_eq!(log.addr, UNISWAP3);
	assert_eq!(log.datetime, "2021-05-05T21:42:11".parse().unwrap());
	assert_eq!(log.block_number, 12_376_729);
	assert_eq!(log.block_hash, b256!("0x3496d03e6efd9a02417c713fa0de00915b78581a2eaf0e8b3fce435a96ab02c7"));
	assert_eq!(log.tx_hash, b256!("0x125e0b641d4a4b08806bf52c0c6757648c9963bcda8681e4f996f09e00d4c2cc"));

	let LogData::Uniswap3(Uniswap3::Initialize { price }) = log.data else {
		panic!("Parser failed: {:?}", log.data);
	};
	assert_eq!(price, 1_350_174_849_792_634_181_862_360_983_626_536_u128);
}

#[test]
fn test_log_new_uniswap3pool_mint()
{
	let log = Log::new(UNISWAP3, LogType::Uniswap3, LOG_MINT).unwrap();
	assert_eq!(log.addr, UNISWAP3);
	assert_eq!(log.datetime, "2021-05-05T21:42:11".parse().unwrap());
	assert_eq!(log.block_number, 12_376_729);
	assert_eq!(log.block_hash, b256!("0x3496d03e6efd9a02417c713fa0de00915b78581a2eaf0e8b3fce435a96ab02c7"));
	assert_eq!(log.tx_hash, b256!("0x125e0b641d4a4b08806bf52c0c6757648c9963bcda8681e4f996f09e00d4c2cc"));

	let LogData::Uniswap3(Uniswap3::Mint {
		tick_lower, tick_upper, liquidity,
	}) = log.data else {
		panic!("Parser failed: {:?}", log.data);
	};
	assert_eq!(tick_lower.as_i32(), 191_150_i32);
	assert_eq!(tick_upper.as_i32(), 198_080_i32);
	assert_eq!(liquidity, 345_073_104_699_360);
}

#[test]
fn test_log_new_uniswap3pool_burn()
{
	let log = Log::new(UNISWAP3, LogType::Uniswap3, LOG_BURN).unwrap();
	assert_eq!(log.addr, UNISWAP3);
	assert_eq!(log.datetime, "2021-05-05T22:27:41".parse().unwrap());
	assert_eq!(log.block_number, 12_376_958);
	assert_eq!(log.block_hash, b256!("0x5a5cfcf1e1afa590672bb030cfb5c9a51764f79cd6703c3ae211eea61ed94438"));
	assert_eq!(log.tx_hash, b256!("0x7258050fbb90fa41f73505c552a973113ffc87c67ddd19b37dff7adb6bded18e"));

	let LogData::Uniswap3(Uniswap3::Burn {
		tick_lower, tick_upper, liquidity,
	}) = log.data else {
		panic!("Parser failed: {:?}", log.data);
	};
	assert_eq!(tick_lower.as_i32(), 191_150_i32);
	assert_eq!(tick_upper.as_i32(), 198_080_i32);
	assert_eq!(liquidity, 310_565_794_229_424);
}

#[test]
fn test_log_new_uniswap3pool_swap1()
{
	let log = Log::new(UNISWAP3, LogType::Uniswap3, LOG_SWAP1).unwrap();
	assert_eq!(log.addr, UNISWAP3);
	assert_eq!(log.datetime, "2021-05-05T22:15:01".parse().unwrap());
	assert_eq!(log.block_number, 12_376_891);
	assert_eq!(log.block_hash, b256!("0x058801437bd761eb140351d50fd2f0ee6c6caf9a338e2eca80c28be59f54787e"));
	assert_eq!(log.tx_hash, b256!("0x0804ff007263a885191f23c808a9346e62d502a1fc23be82eb14052408d76ae2"));

	let LogData::Uniswap3(Uniswap3::Swap {
		amount0, amount1, limit, input,
	}) = log.data else {
		panic!("Parser failed: {:?}", log.data);
	};
	assert_eq!(amount0.as_i64(), -119_744_094);
	assert_eq!(amount1.as_i64(), 35_000_000_000_000_000);
	assert_eq!(limit, 1_358_206_768_703_179_146_794_161_129_278_934_u128);
	assert!(input.is_none());
}

#[test]
fn test_log_new_uniswap3pool_swap2()
{
	let log = Log::new(UNISWAP3, LogType::Uniswap3, LOG_SWAP2).unwrap();
	assert_eq!(log.addr, UNISWAP3);
	assert_eq!(log.datetime, "2021-05-05T22:15:01".parse().unwrap());
	assert_eq!(log.block_number, 12_376_891);
	assert_eq!(log.block_hash, b256!("0x058801437bd761eb140351d50fd2f0ee6c6caf9a338e2eca80c28be59f54787e"));
	assert_eq!(log.tx_hash, b256!("0x0804ff007263a885191f23c808a9346e62d502a1fc23be82eb14052408d76ae2"));

	let LogData::Uniswap3(Uniswap3::Swap {
		amount0, amount1, limit, input,
	}) = log.data else {
		panic!("Parser failed: {:?}", log.data);
	};
	assert_eq!(amount0.as_i64(), -119_744_094);
	assert_eq!(amount1.as_i64(), 35_000_000_000_000_000);
	assert_eq!(limit, 1_358_206_768_703_179_146_794_161_129_278_934_u128);
	assert_eq!(input.unwrap().as_i64(), 35_000_000_000_000_001);
}

#[test]
fn test_log_new_uniswap3pool_flash()
{
	let log = Log::new(UNISWAP3, LogType::Uniswap3, LOG_FLASH).unwrap();
	assert_eq!(log.addr, UNISWAP3);
	assert_eq!(log.datetime, "2023-11-02T10:25:23".parse().unwrap());
	assert_eq!(log.block_number, 18_483_794);
	assert_eq!(log.block_hash, b256!("0xc35bc435b1d335ee750728ae13c162f36504cb94fa7d604f46effaa2da0c9054"));
	assert_eq!(log.tx_hash, b256!("0x2f3dee464524cffb927b964e653c88ff577c344b5594c6d80fdbfe9b96ae5cab"));

	let LogData::Uniswap3(Uniswap3::Flash {
		amount0, amount1, paid0, paid1,
	}) = log.data else {
		panic!("Parser failed: {:?}", log.data);
	};
	assert_eq!(amount0, 282_976);
	assert_eq!(amount1, 0);
	assert_eq!(paid0, 142);
	assert_eq!(paid1, 0);
}
