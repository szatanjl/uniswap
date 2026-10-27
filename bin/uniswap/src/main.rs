mod cmd;
mod config;
mod fs;
mod log;
mod logs;
mod provider;
mod tornado;

use std::{
	future,
	io::Error as IoError,
	path::PathBuf,
	process::ExitCode,
	result::Result as StdResult,
	time::Duration,
};

use alloy::primitives::BlockNumber;
use clap::{ArgAction::Count, Args, Error as CliError, Parser, Subcommand};
use thiserror::Error;
use tokio::{
	select,
	runtime::Runtime,
	signal::unix::{SignalKind, signal},
	time::sleep,
};

use self::{
	cmd::{
		CheckError, CheckOpts, CleanError, DownloadError,
		GetLogsError, check, clean, download, get_logs,
	},
	config::{Error as ConfigError, Config},
	log::{error, init_logs},
};

#[derive(Debug, Error)]
enum Error {
	#[error("{0}")]
	Cli(#[from] CliError),
	#[error("Setup error: {0}")]
	Setup(IoError),
	#[error("Config error: {0}")]
	Config(#[from] ConfigError),
	#[error("Clean error: {0}")]
	Clean(#[from] CleanError),
	#[error("Check error: {0}")]
	Check(#[from] CheckError),
	#[error("Download error: {0}")]
	Download(#[from] DownloadError),
	#[error("Get logs error: {0}")]
	GetLogs(#[from] GetLogsError),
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
	#[arg(short, long, action = Count)]
	clean: u8,
	#[arg(short, long)]
	timeout: Option<u64>,
	#[command(subcommand)]
	cmd: Cmd,
}

#[derive(Debug, Subcommand)]
enum Cmd {
	Check(Check),
	Clean,
	Download(Download),
	GetLogs(GetLogs),
}

#[derive(Debug, Args)]
struct Check {
	#[arg(short = 'r', long)]
	no_resume: bool,
	#[arg(short = 's', long)]
	no_save: bool,
	contracts: Vec<String>,
}

#[derive(Debug, Args)]
struct Download {
	#[arg(short, long, default_value = "false")]
	fast: bool,
	contracts: Vec<String>,
}

#[derive(Debug, Args)]
struct GetLogs {
	contract: String,
	from_block: BlockNumber,
	to_block: BlockNumber,
}

fn main() -> ExitCode
{
	if let Err(e) = run() {
		error!("{}", e);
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
	init_logs().map_err(Error::Setup)?;
	let rt = Runtime::new().map_err(Error::Setup)?;

	rt.block_on(run_async(cli))
}

async fn run_async(cli: Cli) -> Result
{
	let mut sigint = signal(SignalKind::interrupt()).map_err(Error::Setup)?;
	let mut sigterm = signal(SignalKind::terminate()).map_err(Error::Setup)?;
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
	if cli.clean > 0 || matches!(cli.cmd, Cmd::Clean) {
		let level = if cli.clean > 0 { cli.clean } else { 2 };
		clean(&cli.dir, level)?;
	}

	match cli.cmd {
		Cmd::Check(args) => {
			let config = Config::new(&cli.config)?;
			let opts = CheckOpts {
				resume: !args.no_resume,
				save: !args.no_save,
			};
			check(&config, &cli.dir, &args.contracts, opts).await?;
		},
		Cmd::Clean => {},
		Cmd::Download(args) => {
			let config = Config::new(&cli.config)?;
			download(&config, &cli.dir, &args.contracts, args.fast).await?;
		},
		Cmd::GetLogs(args) => {
			let config = Config::new(&cli.config)?;
			get_logs(
				&config,
				&cli.dir,
				args.contract,
				args.from_block,
				args.to_block,
			).await?;
		}
	}

	Ok(())
}
