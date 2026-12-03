use std::{
	error::Error as ErrorTrait,
	io::Error as IoError,
	path::PathBuf,
	process::ExitCode,
	result::Result as StdResult,
};

use clap::{Error as CliError, Parser};
use thiserror::Error;
use tokio::{
	runtime::Runtime,
	task::JoinSet,
	time::{Duration, Instant, sleep_until}
};
use tracing::{error, info};
use tracing_subscriber::fmt::try_init;

#[derive(Debug, Error)]
enum Error {
	#[error("Quit unexpectedly")]
	Quit,
	#[error("{0}")]
	Cli(#[from] CliError),
	#[error("Logs error: {0}")]
	Logs(Box<dyn ErrorTrait + Send + Sync>),
	#[error("Runtime error: {0}")]
	Runtime(IoError),
}

type Result<T = (), E = Error> = StdResult<T, E>;

#[derive(Debug, Parser)]
struct Cli {
	#[arg(short, long, default_value = "foundry.toml")]
	config: PathBuf,
	#[arg(short, long, default_value = "target/uniswapd/db")]
	db: PathBuf,
	#[arg(short, long, default_value = "target/uniswapd/logs")]
	logs: PathBuf,
}

#[expect(clippy::print_stderr, reason = "Print error")]
fn main() -> ExitCode
{
	let err = match run() {
		Ok(()) => Error::Quit,
		Err(e) => e,
	};
	error!("{}", err);
	eprintln!("{}", err);

	ExitCode::from(match err {
		Error::Quit => 1,
		Error::Cli(_) => 2,
		Error::Logs(_) => 253,
		Error::Runtime(_) => 254,
	})
}

fn run() -> Result
{
	let cli = Cli::try_parse()?;

	try_init().map_err(Error::Logs)?;
	info!("=== RUN ===");
	info!("Config:   {}", cli.config.display());
	info!("Database: {}", cli.db.display());
	info!("Logs:     {}", cli.logs.display());

	// TODO: init db
	// TODO: init config

	let rt = Runtime::new().map_err(Error::Runtime)?;
	rt.block_on(run_async());

	Ok(())
}

async fn run_async()
{
	info!("Run tasks...");

	let mut tasks = JoinSet::new();
	tasks.spawn(run_task(Duration::from_secs(5), async || {
		info!("Reallocate");
		Ok::<(), Error>(())
	}));

	tasks.join_next().await;
}

async fn run_task<F, Fut, E>(interval: Duration, func: F)
where
	F: Fn() -> Fut,
	Fut: Future<Output = Result<(), E>>,
	E: ErrorTrait,
{
	loop {
		let instant = Instant::now() + interval;
		if let Err(e) = func().await {
			error!("{}", e);
		}
		sleep_until(instant).await;
	}
}
