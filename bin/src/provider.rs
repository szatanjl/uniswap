use std::{error::Error as StdError, sync::Arc, time::Duration};

use alloy::{
	network::{AnyNetwork, Network},
	primitives::{BlockNumber, TxHash, U64},
	providers::{
		Identity, Provider as ProviderTrait, ProviderBuilder,
		ProviderCall, RootProvider,
		fillers::{FillProvider, JoinFill, RecommendedFillers},
		transport::{TransportError, TransportResult},
	},
	rpc::{client::NoParams, types::{Filter, Log}},
};
use alloy_chains::NamedChain;
use async_trait::async_trait;
use futures::future::FutureExt as _;
use tokio::time::sleep;

use crate::config::Config;

const RETRY_GET_BLOCK_NUMBER: u64 = 3;
const RETRY_GET_LOGS: u64 = 7;
const RETRY_GET_TX_RECEIPT: u64 = 5;

#[derive(Debug, Clone)]
pub struct Provider(Arc<ProviderInner>);

#[derive(Debug)]
struct ProviderInner {
	_public: BaseProvider,
	publicnode: BaseProvider,
	alchemy: BaseProvider,
}

type Filler = JoinFill<Identity, <AnyNetwork as RecommendedFillers>::RecommendedFillers>;
type BaseProvider = FillProvider<Filler, RootProvider<AnyNetwork>, AnyNetwork>;

#[async_trait]
impl ProviderTrait<AnyNetwork> for Provider
{

fn root(&self) -> &RootProvider<AnyNetwork>
{
	unimplemented!("Unsupported Provider method")
}

fn get_block_number(&self) -> ProviderCall<NoParams, U64, BlockNumber>
{
	let this = self.clone();

	async move {
		retry(RETRY_GET_BLOCK_NUMBER, || {
			this.0.publicnode.get_block_number()
		}).await
	}.boxed().into()
}

async fn get_logs(&self, filter: &Filter) -> TransportResult<Vec<Log>>
{
	retry(RETRY_GET_LOGS, || self.0.publicnode.get_logs(filter)).await
}

fn get_transaction_receipt(
	&self,
	hash: TxHash,
) -> ProviderCall<(TxHash,), Option<<AnyNetwork as Network>::ReceiptResponse>>
{
	let this = self.clone();

	async move {
		let res = retry(RETRY_GET_TX_RECEIPT, || {
			this.0.publicnode.get_transaction_receipt(hash)
		}).await;

		if matches!(res, Ok(Some(_))) {
			return res;
		}

		retry(RETRY_GET_TX_RECEIPT, || {
			this.0.alchemy.get_transaction_receipt(hash)
		}).await
	}.boxed().into()
}

}

impl Provider
{

pub async fn new(config: &Config, chain: NamedChain) -> TransportResult<Self>
{
	let Some(rpcs) = config.rpcs.get(&chain) else {
		let err = format!("Unsupported chain: {}", chain);
		return Err(TransportError::local_usage_str(&err));
	};

	let public = ProviderBuilder::new_with_network().connect(&rpcs.public).await?;
	let publicnode = ProviderBuilder::new_with_network().connect(&rpcs.publicnode).await?;
	let alchemy = ProviderBuilder::new_with_network().connect(&rpcs.alchemy).await?;
	let inner = ProviderInner { _public: public, publicnode, alchemy };

	Ok(Self(Arc::new(inner)))
}

}

async fn retry<T, E, F, Fut>(
	mut tries: u64,
	mut func: F,
) -> Result<T, E>
where
	E: StdError,
	F: FnMut() -> Fut,
	Fut: Future<Output = Result<T, E>>,
{
	const MAX_DELAY: Duration = Duration::from_secs(30);
	let mut delay = Duration::from_secs(1);

	loop {
		match func().await {
			Ok(v) => return Ok(v),
			Err(e) => {
				if tries <= 1 {
					return Err(e);
				}
			},
		}
		sleep(delay).await;
		tries -= 1;
		delay = MAX_DELAY.min(delay * 2);
	}
}
