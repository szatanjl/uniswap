use std::{fmt::Debug, path::Path, result::Result as StdResult};

use alloy::{eips::BlockId, primitives::Address};
use async_trait::async_trait;
use thiserror::Error;

use crate::provider::Provider;
use super::{
	log::Log, lp3::Error as Lp3, tornado::Error as Tornado,
	uniswap3::Error as Uniswap3,
};

#[derive(Debug, Error)]
pub enum Error {
	#[error("{0}")]
	Tornado(#[from] Tornado),
	#[error("{0}")]
	Uniswap3(#[from] Uniswap3),
	#[error("{0}")]
	Lp3(#[from] Lp3),
}

pub type Result<T, E = Error> = StdResult<T, E>;

#[async_trait]
pub trait Verify<'a>: Debug + Send + Sync + 'a
{

async fn new(addr: Address, provider: &'a Provider, load: &Path) -> Result<Self>
	where Self: Sized;
async fn flush(&mut self, path: &Path) -> Result<()>;
async fn verify_log(&mut self, log: &Log) -> Result<()>;
async fn verify_part(&self, block: BlockId) -> Result<()>;

fn boxed(self) -> Box<dyn Verify<'a>> where Self: Sized
{
	Box::new(self)
}

}

#[async_trait]
impl<'a> Verify<'a> for ()
{

async fn new(_addr: Address, _provider: &'a Provider, _load: &Path) -> Result<Self>
{
	Ok(())
}

async fn flush(&mut self, _path: &Path) -> Result<()>
{
	Ok(())
}

async fn verify_log(&mut self, _log: &Log) -> Result<()>
{
	Ok(())
}

async fn verify_part(&self, _block: BlockId) -> Result<()>
{
	Ok(())
}

}
