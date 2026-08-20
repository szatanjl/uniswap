use std::{fmt::Debug, result::Result as StdResult};

use alloy::primitives::{Address, BlockHash, BlockNumber};
use async_trait::async_trait;
use thiserror::Error;

use crate::provider::Provider;
use super::{log::Log, tornado::Error as Tornado};

#[derive(Debug, Error)]
pub enum Error {
	#[error("{0}")]
	Tornado(#[from] Tornado),
}

pub type Result<T, E = Error> = StdResult<T, E>;

#[async_trait]
pub trait Verify<'a>: Debug + Send + Sync + 'a
{

async fn new(
	addr: Address,
	provider: &'a Provider,
) -> Result<Self> where Self: Sized;
async fn verify_log(&mut self, log: &Log) -> Result<()>;
async fn verify_part(
	&self,
	block_hash: BlockHash,
	block_number: BlockNumber,
) -> Result<()>;

fn boxed(self) -> Box<dyn Verify<'a>> where Self: Sized
{
	Box::new(self)
}

}
