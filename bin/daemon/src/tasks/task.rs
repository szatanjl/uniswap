use async_trait::async_trait;
use tokio::time::{Duration, Instant, sleep_until};

#[async_trait]
pub trait Task: Sized
{

const INTERVAL: Duration;

async fn run(&mut self);

async fn spawn(mut self)
{
	loop {
		let instant = Instant::now() + Self::INTERVAL;
		self.run().await;
		sleep_until(instant).await;
	}
}

}
