mod db;
mod log;
mod tasks;

use std::{
	io::Error as IoError,
	path::PathBuf,
	process::ExitCode,
	result::Result as StdResult,
};

use clap::{Error as CliError, Parser};
use thiserror::Error;
use tokio::{runtime::Runtime, task::JoinSet};

use self::{
	db::{Config, ConfigError, Db, DbError},
	log::{Error as LogsError, error, info, init_error_logs, init_logs},
	tasks::{Reallocate, Reports, Task as _},
};

#[derive(Debug, Error)]
enum Error {
	#[error("Quit unexpectedly")]
	Quit,
	#[error("{0}")]
	Cli(#[from] CliError),
	#[error("Config error: {0}")]
	Config(#[from] ConfigError),
	#[error("Database error: {0}")]
	Db(#[from] DbError),
	#[error("Logs error: {0}")]
	Logs(LogsError),
	#[error("Runtime error: {0}")]
	Runtime(IoError),
}

type Result<T = (), E = Error> = StdResult<T, E>;

#[derive(Debug, Parser)]
struct Cli {
	#[arg(short, long, default_value = "target/daemon/daemon.conf")]
	config: PathBuf,
	#[arg(short, long, default_value = "target/daemon/db")]
	db: PathBuf,
	#[arg(short, long, default_value = "target/daemon/logs")]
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
		Error::Config(_) | Error::Db(_) | Error::Logs(_)  => 3,
		Error::Runtime(_) => 254,
	})
}

fn run() -> Result
{
	let cli = Cli::try_parse()?;
	init_logs(&cli.logs).map_err(Error::Logs)?;

	info!("=== RUN ===");
	info!("Config:   {}", cli.config.display());
	info!("Database: {}", cli.db.display());
	info!("Logs:     {}", cli.logs.display());

	let config = Config::new(&cli.config)?;
	let db = Db::new(config, &cli.db)?;

	let rt = Runtime::new().map_err(Error::Runtime)?;
	rt.block_on(run_async(cli, db));

	Ok(())
}

async fn run_async(cli: Cli, db: Db)
{
	let mut tasks = JoinSet::new();
	init_error_logs(db.last_error);

	info!("Run reports task...");
	let reports = Reports {
		dir: cli.logs,
		smtp: db.smtp,
		report_errors: db.report_errors,
		report_summary: db.report_summary,
		last_error: &log::LAST_ERROR,
	};
	tasks.spawn(reports.spawn());

	info!("Run reallocate tasks...");
	for chain in db.chains {
		let reallocate = Reallocate {
			privkey: db.privkey,
			chain,
		};
		tasks.spawn(reallocate.spawn());
	}

	tasks.join_next().await;
}
