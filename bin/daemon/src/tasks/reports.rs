use std::result::Result as StdResult;

use async_trait::async_trait;
use parking_lot::Mutex;
use thiserror::Error;
use tokio::time::Duration;

use crate::{
	db::{Date, DateFile, Month},
	log::{error, info},
};
use super::Task;

#[derive(Debug, Error)]
enum Error {
}

type Result<T = (), E = Error> = StdResult<T, E>;

#[derive(Debug)]
pub struct Reports {
	pub smtp: String,
	pub report_errors: DateFile,
	pub report_summary: DateFile,
	pub last_error: &'static Mutex<DateFile>,
}

#[async_trait]
impl Task for Reports
{

const INTERVAL: Duration = Duration::from_mins(15);

async fn run(&mut self)
{
	let now = Date::now();

	let errors = self.report_errors.get();
	let summary = self.report_summary.get();
	let last_error = self.last_error.lock().get();

	if now.day() > errors.day() && last_error > errors {
		let res = report_errors(
			errors.month(),
			now.month(),
			&self.smtp,
		).await;
		match res {
			Ok(()) => info!("Report errors"),
			Err(e) => error!("Report errors: {}", e),
		}
	}

	if now.month() > summary.month() {
		let res = report_summary(
			summary.month(),
			now.month(),
			&self.smtp,
		).await;
		match res {
			Ok(()) => info!("Report summary"),
			Err(e) => error!("Report summary: {}", e),
		}
	}
}

}

#[expect(clippy::unused_async, reason = "TODO")]
async fn report_errors(_from: Month, _to: Month, _smtp: &str) -> Result
{
	Ok(())
}

#[expect(clippy::unused_async, reason = "TODO")]
async fn report_summary(_from: Month, _to: Month, _smtp: &str) -> Result
{
	Ok(())
}
