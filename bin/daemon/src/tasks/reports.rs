use std::{
	fs::read,
	io::Error as IoError,
	path::{Path, PathBuf},
	result::Result as StdResult,
};

use async_trait::async_trait;
use lettre::{
	AsyncSmtpTransport, AsyncTransport as _, Message, Tokio1Executor,
	error::Error as EmailError,
	message::{Attachment, MultiPart, SinglePart, header::ContentType},
	transport::smtp::Error as SmtpError,
};
use thiserror::Error;
use tokio::time::Duration;

use crate::{
	db::{Date, DateFile, Month},
	log::{LastError, error, info},
};
use super::Task;

#[derive(Debug, Error)]
enum Error {
	#[error("Filesystem error: {0}: {1}")]
	Io(PathBuf, IoError),
	#[error("Email error: {0}")]
	Email(#[from] EmailError),
	#[error("Smtp error: {0}")]
	Smtp(#[from] SmtpError),
}

type Result<T = (), E = Error> = StdResult<T, E>;

#[derive(Debug)]
pub struct Reports {
	pub dir: PathBuf,
	pub smtp: AsyncSmtpTransport<Tokio1Executor>,
	pub report_errors: DateFile,
	pub report_summary: DateFile,
	pub last_error: &'static LastError,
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

	if now.day() > errors.day() && self.last_error.get() > errors {
		match self.report_errors(errors.month(), now).await {
			Ok(()) => {
				self.report_errors.set();
				info!("Report errors");
			},
			Err(e) => error!("Report errors: {}", e),
		}
	}

	if now.month() > summary.month() {
		match self.report_summary(summary.month(), now).await {
			Ok(()) => {
				self.report_summary.set();
				info!("Report summary");
			},
			Err(e) => error!("Report summary: {}", e),
		}
	}
}

}

impl Reports
{

#[expect(clippy::unwrap_used, reason = "Never panics or bug")]
async fn report_errors(&self, from: Month, to: Date) -> Result
{
	let body = format!("Last errors:\n    ...\n{}", self.last_error);
	let content = create_email(body, &self.dir, from, to.month())?;

	let email = Message::builder()
		.from("uniswap <reports@uniswap>".parse().unwrap())
		.to("uniswap <uniswap@lszj.org>".parse().unwrap())
		.subject(format!("[REPORTS] Errors: {}", to.day()))
		.multipart(content)?;

	self.smtp.send(email).await?;
	Ok(())
}

#[expect(clippy::unwrap_used, reason = "Never panics or bug")]
async fn report_summary(&self, from: Month, to: Date) -> Result
{
	let body = String::from("Summary");
	let content = create_email(body, &self.dir, from, to.month())?;

	let email = Message::builder()
		.from("uniswap <reports@uniswap>".parse().unwrap())
		.to("uniswap <uniswap@lszj.org>".parse().unwrap())
		.subject(format!("[REPORTS] Summary: {}", to.month()))
		.multipart(content)?;

	self.smtp.send(email).await?;
	Ok(())
}

}

fn create_email(
	body: String,
	dir: &Path,
	mut from: Month,
	to: Month,
) -> Result<MultiPart>
{
	let mut email = MultiPart::mixed().singlepart(SinglePart::plain(body));

	while from <= to {
		let fname = dir.join(format!("{}.log", from));
		let log = read(&fname).map_err(|e| Error::Io(fname, e))?;
		let attachment = Attachment::new(format!("{}.log", from))
			.body(log, ContentType::TEXT_PLAIN);
		email = email.singlepart(attachment);
		from = from.next();
	}

	Ok(email)
}
