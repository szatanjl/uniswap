use std::{
	fs::File,
	io::{BufWriter, Error as IoError, copy},
	path::{Path, PathBuf},
	result::Result as StdResult,
	time::Duration,
};

use alloy::{
	contract::Error as ContractError,
	eips::BlockId,
	network::{AnyNetwork, Ethereum, EthereumWallet},
	node_bindings::NodeError as AnvilError,
	primitives::{Address, TxHash, address, aliases::{I24, U160}},
	providers::{
		Identity, ProviderBuilder, RootProvider,
		ext::AnvilApi as _,
		fillers::{
			FillProvider, JoinFill, RecommendedFillers,
			WalletFiller,
		},
		layers::AnvilProvider,
		transport::TransportError,
	},
};
use async_trait::async_trait;
use flate2::read::GzDecoder;
use futures::{StreamExt as _, TryStreamExt as _, stream};
use thiserror::Error;
use tokio::time::sleep;

use crate::provider::Provider;
use super::{
	log::Log,
	sol::{IUniswapV3Pool::IUniswapV3PoolInstance, Pool3::Pool3Instance},
	super::{
		log::{Log as RawLog, LogData},
		verify::{Result as VerifyResult, Verify},
	},
};

const POOL_ADDR: Address = address!("0xe7f1725E7734CE288F8367e1Bb143E90bb3F0512");
const TICK_MAX: i32 = 887_272;
const BATCH_SIZE: usize = 64;
const TICKS_COUNT: usize = 1024;

#[derive(Debug, Error)]
pub enum Error {
	#[error("Filesystem error: {0}: {1}")]
	Io(PathBuf, IoError),
	#[error("Transport error: {0}")]
	TransportError(#[from] TransportError),
	#[error("Anvil error: {0}")]
	AnvilError(#[from] AnvilError),
	#[error("Contract error: {0}")]
	ContractError(#[from] ContractError),
	#[error("Invalid Uniswap3 log")]
	InvalidLog,
	#[error("Tx failed: {0}")]
	TxFailed(TxHash),
	#[error("Cannot run swap")]
	Swap,
	#[error("Invalid spacing, expected {0}, got {1}")]
	InvalidSpacing(i32, i32),
	#[error("Invalid fees")]
	InvalidFees,
	#[error("Invalid liquidity")]
	InvalidLiquidity,
	#[error("Invalid price")]
	InvalidPrice,
	#[error("Invalid ticks: {0}")]
	InvalidTicks(i32),
}

pub type Result<T, E = Error> = StdResult<T, E>;

#[derive(Debug)]
pub struct Verificator<'a> {
	pool: Pool3Instance<LocalProvider>,
	local: IUniswapV3PoolInstance<LocalProvider>,
	remote: IUniswapV3PoolInstance<&'a Provider, AnyNetwork>,
}

type Filler = JoinFill<Identity, <Ethereum as RecommendedFillers>::RecommendedFillers>;
type LocalProvider = FillProvider<
	JoinFill<Filler, WalletFiller<EthereumWallet>>,
	AnvilProvider<RootProvider>,
>;

#[async_trait]
impl<'a> Verify<'a> for Verificator<'a>
{

async fn new(
	addr: Address,
	provider: &'a Provider,
	load: &Path,
) -> VerifyResult<Self>
{
	Ok(Self::new_(addr, provider, load).await?)
}

async fn flush(&mut self, path: &Path) -> VerifyResult<()>
{
	let bytes = self.pool.provider().anvil_dump_state().await
		.map_err(Error::TransportError)?;
	let mut decoder = GzDecoder::new(&bytes[..]);
	let file = File::create_new(path).map_err(|e| Error::Io(path.into(), e))?;
	let mut file = BufWriter::new(file);
	copy(&mut decoder, &mut file).map_err(|e| Error::Io(path.into(), e))?;

	Ok(())
}

#[expect(clippy::pattern_type_mismatch, reason = "To avoid using `ref`")]
async fn verify_log(&mut self, log: &RawLog) -> VerifyResult<()>
{
	let LogData::Uniswap3(data) = &log.data else {
		return Err(Error::InvalidLog.into());
	};

	// Anvil fails from time to time for some reason.  Retrying helps.
	let mut res = self.run(data).await;
	if matches!(res, Err(Error::TxFailed(_))) {
		res = self.run(data).await;
	}
	if matches!(res, Err(Error::TxFailed(_))) {
		sleep(Duration::from_millis(100)).await;
		res = self.run(data).await;
	}

	Ok(res?)
}

async fn verify_part(&self, block: BlockId) -> VerifyResult<()>
{
	Ok(self.verify_part_(block).await?)
}

}

impl<'a> Verificator<'a>
{

async fn new_(
	addr: Address,
	provider: &'a Provider,
	load: &Path,
) -> Result<Self>
{
	let remote = IUniswapV3PoolInstance::new(addr, provider);

	let provider = ProviderBuilder::new_with_network()
		.connect_anvil_with_wallet_and_config(|anvil| {
			anvil.args([
				"--prune-history".as_ref(),
				"--transaction-block-keeper".as_ref(), "1".as_ref(),
				"--load-state".as_ref(), load.as_os_str(),
			])
		})?;
	let pool = Pool3Instance::new(POOL_ADDR, provider.clone());

	let local = pool.POOL().call().await?;
	let local = IUniswapV3PoolInstance::new(local, provider);

	Ok(Self { pool, local, remote })
}

async fn run(&self, log: &Log) -> Result<()>
{
	let receipt = match *log {
		Log::Initialize { price } => {
			self.pool.initialize(price).send_sync().await
		},
		Log::Mint { tick_lower, tick_upper, liquidity } => {
			self.pool.mint(tick_lower, tick_upper, liquidity)
				.send_sync().await
		},
		Log::Burn { tick_lower, tick_upper, liquidity } => {
			self.pool.burn(tick_lower, tick_upper, liquidity)
				.send_sync().await
		},
		Log::Flash { amount0, amount1, paid0, paid1 } => {
			self.pool.flash(amount0, amount1, paid0, paid1)
				.send_sync().await
		},
		Log::Swap { amount0, amount1, limit, input } => {
			let (zfo, input_, output, limit1) = if amount0.is_positive() {
				(true, amount0, amount1, limit - U160::ONE)
			} else {
				(false, amount1, amount0, limit + U160::ONE)
			};
			let input = input.unwrap_or(input_);
			let limit0 = if output.is_zero() { limit1 } else { limit };

			let mut swap = self.pool.swap(zfo, input, limit0);
			let mut res = swap.call().await?;

			// There are some off-by-one "errors"
			if res.amount0 != amount0 || res.amount1 != amount1 {
				swap = self.pool.swap(zfo, input, limit1);
				res = swap.call().await?;
			}

			if res.amount0 == amount0 && res.amount1 == amount1 {
				swap.send_sync().await
			} else {
				return Err(Error::Swap);
			}
		},
	}?;

	if receipt.status() {
		Ok(())
	} else {
		Err(Error::TxFailed(receipt.transaction_hash))
	}
}

async fn verify_part_(&self, block: BlockId) -> Result<()>
{
	let spacing = self.local.tickSpacing().call().await?.as_i32();
	let remote = self.remote.tickSpacing().call().await?.as_i32();

	if spacing != remote {
		return Err(Error::InvalidSpacing(remote, spacing));
	}

	let local = self.local.feeGrowthGlobal0X128().call().await?;
	let remote = self.remote.feeGrowthGlobal0X128().block(block).call().await?;

	if local != remote {
		return Err(Error::InvalidFees);
	}

	let local = self.local.feeGrowthGlobal1X128().call().await?;
	let remote = self.remote.feeGrowthGlobal1X128().block(block).call().await?;

	if local != remote {
		return Err(Error::InvalidFees);
	}

	let local = self.local.protocolFees().call().await?;
	let remote = self.remote.protocolFees().block(block).call().await?;

	if local.token0 != remote.token0 || local.token1 != remote.token1 {
		return Err(Error::InvalidFees);
	}

	let local = self.local.liquidity().call().await?;
	let remote = self.remote.liquidity().block(block).call().await?;

	if local != remote {
		return Err(Error::InvalidLiquidity);
	}

	let local = self.local.slot0().call().await?;
	let remote = self.remote.slot0().block(block)
		.map(|mut req| { req.set_input_and_data(); req })
		.call().await?;

	if local.sqrtPriceX96 != remote.sqrtPriceX96 ||
	   local.tick != remote.tick {
		return Err(Error::InvalidPrice);
	}

	let cur_tick = local.tick.as_i32();
	let positions = TICK_MAX / 256 / spacing + 1;

	let ticks: Vec<_> = stream::iter(-positions..=positions)
		.map(async |pos| {
			// SAFETY: positions is at most 3466 (TICK_MAX / 256 / 1 + 1)
			let pos_i16 = unsafe { i16::try_from(pos).unwrap_unchecked() };
			let res = self.local.tickBitmap(pos_i16).call().await;
			res.map(|bitmap| (pos, bitmap))
		})
		.buffered(BATCH_SIZE).try_collect().await?;

	let mut ticks: Vec<_> = ticks.into_iter().flat_map(|(pos, bitmap)| {
		(0_u8..=255).filter_map(move |i| {
			let tick = (pos * 256 + i32::from(i)) * spacing;
			bitmap.bit(i.into()).then_some(tick)
		})
	}).collect();

	ticks.sort_unstable_by_key(|tick| {
		(cur_tick - tick).abs().min(TICK_MAX - tick).min(TICK_MAX + tick)
	});

	stream::iter(ticks).take(TICKS_COUNT).map(Ok).try_for_each_concurrent(
		BATCH_SIZE,
		|tick| self.verify_tick(block, tick),
	).await
}

async fn verify_tick(&self, block: BlockId, tick: i32) -> Result<()>
{
	let tick_i24 = I24::unchecked_from(tick);
	let local = self.local.ticks(tick_i24).call().await?;
	let remote = self.remote.ticks(tick_i24).block(block)
		.map(|mut req| { req.set_input_and_data(); req })
		.call().await?;

	assert!(local.initialized, "BUG: Wrong calculations above {}", tick);

	if local.liquidityGross == remote.liquidityGross &&
	   local.liquidityNet == remote.liquidityNet &&
	   local.feeGrowthOutside0X128 == remote.feeGrowthOutside0X128 &&
	   local.feeGrowthOutside1X128 == remote.feeGrowthOutside1X128 &&
	   local.initialized == remote.initialized {
		Ok(())
	} else {
		Err(Error::InvalidTicks(tick))
	}
}

}
