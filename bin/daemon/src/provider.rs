use std::{task::{Context, Poll}, time::Duration};

use alloy::{
	network::{AnyNetwork, EthereumWallet},
	providers::{
		Identity, Provider as ProviderTrait, RootProvider,
		fillers::{FillProvider, JoinFill, RecommendedFillers, WalletFiller},
		transport::{
			BoxTransport, TransportError, TransportErrorKind,
			TransportFut, TransportResult,
		},
	},
	rpc::{
		client::{BuiltInConnectionString, RpcClient},
		json_rpc::{RequestPacket, ResponsePacket},
	},
	signers::local::PrivateKeySigner,
};
use tokio::time::sleep;
use tower::Service;

use crate::log::warn;

const RETRY: u8 = 3;

#[derive(Debug)]
pub struct Provider(BaseProvider);

#[derive(Debug, Clone)]
struct Transport(Vec<BoxTransport>);

type Filler = JoinFill<Identity, <AnyNetwork as RecommendedFillers>::RecommendedFillers>;
type BaseProvider = FillProvider<
	JoinFill<Filler, WalletFiller<EthereumWallet>>,
	RootProvider<AnyNetwork>,
	AnyNetwork,
>;

impl ProviderTrait<AnyNetwork> for Provider
{

fn root(&self) -> &RootProvider<AnyNetwork>
{
	self.0.root()
}

}

impl Provider
{

pub async fn new(
	privkey: &PrivateKeySigner,
	urls: &[String],
) -> TransportResult<Self>
{
	let mut rpcs = Vec::new();
	for url in urls {
		rpcs.push(BuiltInConnectionString::connect(url).await?);
	}
	let transport = Transport(rpcs);

	let wallet = EthereumWallet::new(privkey.clone());
	let client = RpcClient::builder().transport(transport, false);
	let provider = Self::builder().network().wallet(wallet).connect_client(client);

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
	let mut res = Err(TransportErrorKind::BackendGone.into());
	let mut rpcs = self.0.clone().into_iter();

	Box::pin(async move {
		while !is_success(&res) && let Some(rpc) = rpcs.next() {
			res = retry(RETRY, rpc, req.clone()).await;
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

async fn retry(
	retries: u8,
	mut rpc: BoxTransport,
	req: RequestPacket,
) -> TransportResult<ResponsePacket>
{
	const MIN_DELAY: Duration = Duration::from_secs(1);
	const MAX_DELAY: Duration = Duration::from_secs(30);

	let mut err = TransportError::NullResp;
	let mut delay = Duration::default();

	for i in 1..=retries {
		sleep(delay).await;
		match rpc.call(req.clone()).await {
			Err(e) => err = e,
			Ok(res) => match res.as_error() {
				Some(e) => err = TransportError::err_resp(e.clone()),
				None => return Ok(res),
			},
		}
		warn!("{}/{}: {} ({:?})", i, retries, err, req);
		delay = (delay * 2).clamp(MIN_DELAY, MAX_DELAY);
	}

	Err(err)
}
