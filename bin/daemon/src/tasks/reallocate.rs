#![expect(dead_code, reason = "TODO")]

use std::result::Result as StdResult;

use alloy::primitives::U256;
use async_trait::async_trait;
use thiserror::Error;
use tokio::time::Duration;

use crate::{db::Chain, log::info};
use super::Task;

#[derive(Debug, Error)]
enum Error {
}

type Result<T = (), E = Error> = StdResult<T, E>;

pub struct Reallocate {
	pub privkey: U256,
	pub chain: Chain,
}

#[async_trait]
impl Task for Reallocate
{

const INTERVAL: Duration = Duration::from_mins(1);

async fn run(&mut self)
{
	info!("Reallocate LP3");
}

}
