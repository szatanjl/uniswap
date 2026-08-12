mod logs;

use std::{
	future,
	io::Error as IoError,
	process::ExitCode,
	result::Result as StdResult,
	time::Duration,
};

use clap::{Error as CliError, Parser};
use thiserror::Error;
use tokio::{
	select,
	runtime::Runtime,
	signal::unix::{SignalKind, signal},
	time::sleep,
};

#[derive(Debug, Error)]
enum Error {
	#[error("{0}")]
	Cli(#[from] CliError),
	#[error("Setup error: {0}")]
	Setup(#[from] IoError),
	#[error("Interrupted")]
	Interrupted,
	#[error("Terminated")]
	Terminated,
	#[error("Timeout")]
	Timeout,
}

type Result<T = (), E = Error> = StdResult<T, E>;

#[derive(Debug, Parser)]
struct Cli {
	#[arg(short, long)]
	timeout: Option<u64>,
}

#[expect(clippy::print_stderr, reason = "Log error")]
fn main() -> ExitCode
{
	if let Err(e) = run() {
		eprintln!("uniswap: error: {}", e);
		exit_code(&e)
	} else {
		ExitCode::SUCCESS
	}
}

fn exit_code(err: &Error) -> ExitCode
{
	ExitCode::from(match *err {
		Error::Cli(_) => 2,
		Error::Setup(_) => 254,
		Error::Interrupted | Error::Terminated => 0,
		Error::Timeout => 3,
	})
}

fn run() -> Result
{
	let cli = Cli::try_parse()?;
	let rt = Runtime::new()?;

	rt.block_on(run_async(&cli))
}

async fn run_async(cli: &Cli) -> Result
{
	let mut sigint = signal(SignalKind::interrupt())?;
	let mut sigterm = signal(SignalKind::terminate())?;
	let timeout = async {
		if let Some(timeout) = cli.timeout {
			sleep(Duration::from_secs(timeout)).await;
			Some(())
		} else {
			future::pending().await
		}
	};

	select! {
		res = run_cmd(cli) => res,
		_ = sigint.recv() => Err(Error::Interrupted),
		_ = sigterm.recv() => Err(Error::Terminated),
		_ = timeout => Err(Error::Timeout),
	}
}

async fn run_cmd(_cli: &Cli) -> Result
{
	sleep(Duration::from_secs(1)).await;

	Ok(())
}
