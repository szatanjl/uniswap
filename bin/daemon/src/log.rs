use std::{
	error::Error,
	fs::{File, create_dir_all},
	io::{Result as IoResult, Write, stderr},
	path::{Path, PathBuf},
};

use chrono::{Datelike as _, Utc};
use parking_lot::Mutex;
pub use tracing::{error, info};
use tracing_subscriber::fmt::{MakeWriter, fmt, time::ChronoUtc};

#[derive(Debug)]
struct Writer {
	dir: PathBuf,
	state: Mutex<State>,
}

#[derive(Debug)]
struct State {
	file: File,
	month: (i32, u32),
}

impl Write for &Writer
{

#[inline]
fn write(&mut self, buf: &[u8]) -> IoResult<usize>
{
	let _ = stderr().lock().write(buf);

	let now = Utc::now();
	let month = (now.year(), now.month());
	let mut state = self.state.lock();

	if month != state.month {
		let path = self.dir.join(format!("{:04}-{:02}.log", month.0, month.1));
		state.file = File::options().create(true).append(true).open(path)?;
	}

	state.file.write(buf)
}

#[inline]
fn flush(&mut self) -> IoResult<()>
{
	let mut state = self.state.lock();
	state.file.flush()
}

}

impl<'a> MakeWriter<'a> for Writer
{

type Writer = &'a Self;

fn make_writer(&'a self) -> Self::Writer
{
	self
}

}

pub fn init_logs(dir: &Path) -> Result<(), Box<dyn Error + Send + Sync>>
{
	create_dir_all(dir)?;

	let now = Utc::now();
	let month = (now.year(), now.month());
	let path = dir.join(format!("{:04}-{:02}.log", month.0, month.1));
	let file = File::options().create(true).append(true).open(path)?;

	let writer = Writer {
		dir: dir.into(),
		state: Mutex::new(State {
			file,
			month,
		}),
	};

	fmt()
		.with_timer(ChronoUtc::new(String::from("%Y-%m-%d %H:%M:%S")))
		.with_target(false)
		.with_writer(writer)
		.try_init()?;

	Ok(())
}
