#![expect(
	clippy::arbitrary_source_item_ordering, clippy::pub_with_shorthand,
	reason = "Error macro",
)]

use std::{
	array,
	error::Error as ErrorTrait,
	fmt::{Display, Formatter, Result as FmtResult},
	fs::{File, create_dir_all},
	io::{Error as IoError, Write, stderr},
	path::{Path, PathBuf},
	result::Result as StdResult,
	sync::LazyLock,
};

use parking_lot::Mutex;
pub use tracing::info;
use tracing_subscriber::fmt::{MakeWriter, fmt, time::ChronoUtc};
use thiserror::Error;

use crate::db::{Date, DateFile, Month};

macro_rules! error
{
	($($arg:tt)*) => {{
		let s = format!($($arg)*);
		let _ = $crate::log::LAST_ERROR.push(s);
		tracing::error!($($arg)*);
	}};
}
pub(crate) use error;

pub static LAST_ERROR: LazyLock<LastError> = LazyLock::new(LastError::new);

#[derive(Debug, Error)]
pub enum Error {
	#[error("Filesystem error: {0}: {1}")]
	Io(PathBuf, IoError),
	#[error("Tracing error: {0}")]
	Tracing(Box<dyn ErrorTrait + Send + Sync>),
}

pub type Result<T = (), E = Error> = StdResult<T, E>;

#[derive(Debug)]
pub struct LastError(Mutex<LastErrorInner>);

#[derive(Debug)]
pub struct LastErrorInner {
	date: DateFile,
	buf: [String; 16],
	idx: usize,
}

#[derive(Debug)]
struct Writer {
	dir: PathBuf,
	state: Mutex<State>,
}

#[derive(Debug)]
struct State {
	file: File,
	month: Month,
}

impl Display for LastError
{

#[expect(
	clippy::indexing_slicing, clippy::significant_drop_tightening,
	reason = "False positive",
)]
fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult
{
	let inner = self.0.lock();

	for i in inner.idx..16 {
		writeln!(f, "{}", inner.buf[i])?;
	}
	for i in 0..inner.idx {
		writeln!(f, "{}", inner.buf[i])?;
	}

	Ok(())
}

}

impl LastError
{

pub fn get(&self) -> Date
{
	self.0.lock().date.get()
}

#[expect(clippy::indexing_slicing, reason = "Never panics or bug")]
pub fn push(&self, s: String)
{
	let mut inner = self.0.lock();
	let _ = inner.date.set();
	let idx = inner.idx;
	inner.buf[idx] = s;
	inner.idx = (inner.idx + 1) % 16;
}

fn new() -> Self
{
	Self(Mutex::new(LastErrorInner {
		date: DateFile::null(),
		buf: array::from_fn(|_| String::new()),
		idx: 0,
	}))
}

}

impl Write for &Writer
{

#[inline]
fn write(&mut self, buf: &[u8]) -> Result<usize, IoError>
{
	let _ = stderr().lock().write(buf);

	let month = Date::now().month();
	let mut state = self.state.lock();

	if month != state.month {
		let path = self.dir.join(format!("{}.log", month));
		state.file = File::options().create(true).append(true).open(path)?;
	}

	state.file.write(buf)
}

#[inline]
fn flush(&mut self) -> Result<(), IoError>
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

pub fn init_logs(dir: &Path) -> Result
{
	create_dir_all(dir).map_err(|e| Error::Io(dir.into(), e))?;

	let month = Date::now().month();
	let path = dir.join(format!("{}.log", month));
	let file = File::options().create(true).append(true).open(&path)
		.map_err(|e| Error::Io(path, e))?;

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
		.try_init()
		.map_err(Error::Tracing)?;

	Ok(())
}

pub fn init_error_logs(mut date: DateFile) -> &'static LastError
{
	let _ = date.set();
	LAST_ERROR.0.lock().date = date;

	&LAST_ERROR
}
