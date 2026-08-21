use std::{task::{Context, Poll}, time::Duration};

use alloy::{
	network::AnyNetwork,
	providers::{
		Identity, Provider as ProviderTrait, RootProvider,
		fillers::{FillProvider, JoinFill, RecommendedFillers},
		transport::{
			BoxTransport, TransportError, TransportErrorKind,
			TransportFut, TransportResult,
		},
	},
	rpc::{
		client::{BuiltInConnectionString, RpcClient},
		json_rpc::{RequestPacket, ResponsePacket, SerializedRequest},
	},
};
use alloy_chains::NamedChain;
use tokio::time::sleep;
use tower::Service;

use crate::config::Config;

const RETRY_DEFAULT: u8 = 3;
const RETRY_GET_LOGS: u8 = 7;
const RETRY_GET_TX_RECEIPT: u8 = 5;

#[derive(Debug)]
pub struct Provider(BaseProvider);

#[derive(Debug, Clone)]
struct Transport {
	default: BoxTransport,
	publicnode: BoxTransport,
	alchemy: BoxTransport,
}

type Filler = JoinFill<Identity, <AnyNetwork as RecommendedFillers>::RecommendedFillers>;
type BaseProvider = FillProvider<Filler, RootProvider<AnyNetwork>, AnyNetwork>;

impl ProviderTrait<AnyNetwork> for Provider
{

fn root(&self) -> &RootProvider<AnyNetwork>
{
	self.0.root()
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

	let default = BuiltInConnectionString::connect(&rpcs.default).await?;
	let publicnode = BuiltInConnectionString::connect(&rpcs.publicnode).await?;
	let alchemy = BuiltInConnectionString::connect(&rpcs.alchemy).await?;
	let transport = Transport { default, publicnode, alchemy };

	let client = RpcClient::builder().transport(transport, false);
	let provider = Self::builder().network().connect_client(client);

	Ok(Self(provider))
}

}

impl Service<RequestPacket> for Transport
{

type Response = ResponsePacket;
type Error = TransportError;
type Future = TransportFut<'static>;

fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>>
{
	Poll::Ready(Ok(()))
}

fn call(&mut self, req: RequestPacket) -> Self::Future
{
	let (retries, rpcs) = match req.as_single().map(SerializedRequest::method) {
		Some("eth_call" | "eth_getBalance") => (
			RETRY_DEFAULT,
			[Some(self.publicnode.clone()), None],
		),
		Some("eth_getLogs") => (
			RETRY_GET_LOGS,
			[Some(self.publicnode.clone()), None],
		),
		Some("eth_getTransactionReceipt") => (
			RETRY_GET_TX_RECEIPT,
			[Some(self.publicnode.clone()), Some(self.alchemy.clone())],
		),
		_ => (RETRY_DEFAULT, [Some(self.default.clone()), None]),
	};

	let mut res = Err(TransportErrorKind::BackendGone.into());
	let mut rpcs = rpcs.into_iter();

	Box::pin(async move {
		while !is_success(&res) && let Some(Some(rpc)) = rpcs.next() {
			res = retry(retries, rpc, req.clone()).await;
		}
		res
	})
}

}

fn is_success(res: &TransportResult<ResponsePacket>) -> bool
{
	res.as_ref().is_ok_and(|res| res.payloads().all(|res| {
		res.as_success().is_some_and(|val| val.get() != "null")
	}))
}

#[expect(clippy::print_stderr, clippy::use_debug, reason = "Log errors")]
async fn retry(
	retries: u8,
	mut rpc: BoxTransport,
	req: RequestPacket,
) -> TransportResult<ResponsePacket>
{
	const MIN_DELAY: Duration = Duration::from_secs(1);
	const MAX_DELAY: Duration = Duration::from_secs(30);
	let mut delay = Duration::default();
	let mut err = TransportError::NullResp;

	for i in 1..=retries {
		sleep(delay).await;
		match rpc.call(req.clone()).await {
			Err(e) => err = e,
			Ok(res) => match res.as_error() {
				Some(e) => err = TransportError::err_resp(e.clone()),
				None => return Ok(res),
			},
		}
		eprintln!("uniswap: warn: {}/{}: {} ({:?})", i, retries, err, req);
		delay = (delay * 2).clamp(MIN_DELAY, MAX_DELAY);
	}

	Err(err)
}
