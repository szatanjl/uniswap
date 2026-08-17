mod cmd;
mod config;
mod logs;
mod provider;

use std::{
	future,
	io::Error as IoError,
	path::PathBuf,
	process::ExitCode,
	result::Result as StdResult,
	time::Duration,
};

use clap::{Args, Error as CliError, Parser, Subcommand};
use thiserror::Error;
use tokio::{
	select,
	runtime::Runtime,
	signal::unix::{SignalKind, signal},
	time::sleep,
};

use self::{
	cmd::{CheckError, DownloadError, check, download},
	config::{Error as ConfigError, Config},
};

#[derive(Debug, Error)]
enum Error {
	#[error("{0}")]
	Cli(#[from] CliError),
	#[error("Setup error: {0}")]
	Setup(#[from] IoError),
	#[error("Config error: {0}")]
	Config(#[from] ConfigError),
	#[error("Check error: {0}")]
	Check(#[from] CheckError),
	#[error("Download error: {0}")]
	Download(#[from] DownloadError),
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
	#[arg(short = 'C', long, default_value = "foundry.toml")]
	config: PathBuf,
	#[arg(short = 'D', long, default_value = "logs")]
	dir: PathBuf,
	#[arg(short, long)]
	timeout: Option<u64>,
	#[command(subcommand)]
	cmd: Cmd,
}

#[derive(Debug, Subcommand)]
enum Cmd {
	Check(Check),
	Download(Download),
}

#[derive(Debug, Args)]
struct Check {
	contracts: Vec<String>,
}

#[derive(Debug, Args)]
struct Download {
	contracts: Vec<String>,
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
		Error::Config(_) => 253,
		Error::Interrupted | Error::Terminated => 0,
		Error::Timeout => 3,
		_ => 1,
	})
}

fn run() -> Result
{
	let cli = Cli::try_parse()?;
	let rt = Runtime::new()?;

	rt.block_on(run_async(cli))
}

async fn run_async(cli: Cli) -> Result
{
	let mut sigint = signal(SignalKind::interrupt())?;
	let mut sigterm = signal(SignalKind::terminate())?;
	let timeout = cli.timeout;
	let timeout = async {
		if let Some(timeout) = timeout {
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

async fn run_cmd(cli: Cli) -> Result
{
	match cli.cmd {
		Cmd::Check(args) => {
			check(&cli.dir, &args.contracts)?;
		},
		Cmd::Download(args) => {
			let config = Config::new(&cli.config)?;
			download(&config, &cli.dir, &args.contracts).await?;
		},
	}

	Ok(())
}
