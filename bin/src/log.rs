#![expect(
	clippy::arbitrary_source_item_ordering, clippy::pub_with_shorthand,
	reason = "Macros exports",
)]

use std::{
	fmt::Arguments,
	io::{Error as IoError, Result as IoResult, Write as _, stderr},
	sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};

use libc::{
	STDERR_FILENO, SIGWINCH, SIG_ERR, TIOCGWINSZ,
	c_int, ioctl, sighandler_t, signal, winsize,
};
use parking_lot::Mutex;

macro_rules! _log
{
	($log:expr, $color:expr, $prefix:expr, $fmt:expr, $($arg:tt)*) => {
		$log.write(format_args!(
			concat!(
				"\x1b[1;",
				$color,
				"m",
				$prefix,
				"\x1b[0;",
				$color,
				"m ",
				$fmt,
				"\x1b[0m\n",
			),
			$($arg)*
		)).unwrap();
	};
}

macro_rules! error
{
	(@$log:expr, $fmt:expr, $($arg:tt)*) => {
		$crate::log::_log!($log, "38;5;196", "ERR", $fmt, $($arg)*);
	};
	(@$log:expr, $fmt:expr) => {
		$crate::log::error!($log, $fmt, );
	};
	($fmt:expr, $($arg:tt)*) => {
		$crate::log::error!(@$crate::log::Log::default(), $fmt, $($arg)*);
	};
	($fmt:expr) => {
		$crate::log::error!(@$crate::log::Log::default(), $fmt, );
	};
}

macro_rules! warn_
{
	(@$log:expr, $fmt:expr, $($arg:tt)*) => {
		$crate::log::_log!($log, "38;5;172", "WRN", $fmt, $($arg)*);
	};
	(@$log:expr, $fmt:expr) => {
		$crate::log::warn!($log, $fmt, );
	};
	($fmt:expr, $($arg:tt)*) => {
		$crate::log::warn!(@$crate::log::Log::default(), $fmt, $($arg)*);
	};
	($fmt:expr) => {
		$crate::log::warn!(@$crate::log::Log::default(), $fmt, );
	};
}

macro_rules! info
{
	(@$log:expr, $fmt:expr, $($arg:tt)*) => {
		$crate::log::_log!($log, "39", "INF", $fmt, $($arg)*);
	};
	(@$log:expr, $fmt:expr) => {
		$crate::log::info!($log, $fmt, );
	};
	($fmt:expr, $($arg:tt)*) => {
		$crate::log::info!(@$crate::log::Log::default(), $fmt, $($arg)*);
	};
	($fmt:expr) => {
		$crate::log::info!(@$crate::log::Log::default(), $fmt, );
	};
}

pub(crate) use {_log, error, info, warn_ as warn};

static WINCH: AtomicBool = AtomicBool::new(true);
static LOGS: Mutex<Logs> = Mutex::new(Logs {
	lines: 0,
	columns: 80,
	logs: Vec::new()
});

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Log(Option<usize>);

#[expect(clippy::struct_field_names, reason = "False positive")]
#[derive(Debug)]
struct Logs {
	lines: u16,
	columns: u16,
	logs: Vec<LogBuf>,
}

#[derive(Debug)]
struct LogBuf {
	id: usize,
	log: Vec<u8>,
}

impl Drop for Log
{

fn drop(&mut self)
{
	LOGS.lock().logs.retain(|log| Some(log.id) != self.0);
	let _ = self.write(format_args!(""));
}

}

impl Log
{

pub fn new() -> Self
{
	static ID: AtomicUsize = AtomicUsize::new(1);

	let id = ID.fetch_add(1, Ordering::Relaxed);
	let log = LogBuf { id, log: Vec::new() };
	LOGS.lock().logs.push(log);

	Self(Some(id))
}

#[expect(clippy::significant_drop_tightening, reason = "False positive")]
pub fn write(&self, fmt: Arguments<'_>) -> IoResult<()>
{
	let mut logs = LOGS.lock();
	let mut stderr = stderr().lock();

	if WINCH.swap(false, Ordering::Relaxed) &&
	   let Some(columns) = get_columns() {
		logs.columns = columns;
	}
	let columns = logs.columns;

	if logs.lines > 0 {
		stderr.write_fmt(format_args!("\r\x1b[{}A\x1b[0J", logs.lines))?;
	}
	stderr.write_fmt(fmt)?;

	let mut lines = 0;
	if !logs.logs.is_empty() {
		let columns = columns.min(72).into();
		stderr.write_fmt(format_args!("{0:-<1$}\n", "", columns))?;
		lines += 1;
	}
	for log in &mut logs.logs {
		if Some(log.id) == self.0 {
			log.log.clear();
			log.log.write_fmt(fmt)?;
		}
		stderr.write_all(&log.log)?;
		lines += calc_lines(&log.log, columns);
	}
	logs.lines = lines;

	Ok(())
}

pub fn id(&self) -> usize
{
	self.0.unwrap_or(0)
}

}

#[expect(clippy::as_conversions, reason = "Low-level syscall")]
pub fn init_logs() -> IoResult<()>
{
	// SAFETY: Low-level syscall
	let err = unsafe {
		signal(SIGWINCH, handle_sigwinch as *const () as sighandler_t)
	};

	if err == SIG_ERR {
		Err(IoError::last_os_error())
	} else {
		Ok(())
	}
}

extern "C" fn handle_sigwinch(_sig: c_int)
{
	WINCH.store(true, Ordering::Relaxed);
}

fn get_columns() -> Option<u16>
{
	let mut ws = winsize {
		ws_row: 0, ws_col: 0,
		ws_xpixel: 0, ws_ypixel: 0,
	};

	// SAFETY: Low-level syscall
	let err = unsafe { ioctl(STDERR_FILENO, TIOCGWINSZ, &mut ws) };

	(err == 0).then_some(ws.ws_col)
}

/// Supports tabs, newlines, and printable UTF-8 characters.
/// Each character counts as one column - no support for wide characters.
/// Skips over CSI escape codes, and non-printable and unsupported characters.
fn calc_lines(buf: &[u8], columns: u16) -> u16
{
	const TAB: u16 = 8;

	let columns = columns.max(1);
	let mut lines = 0_u16;
	let mut pos = 0;
	let mut esc = 0;

	for &b in buf {
		if esc > 0 {
			if esc == 1 && b == b'[' {
				esc = 2;
			} else if b >= b'@' && b <= b'~' {
				esc = 0;
			} else {
				// Inside CSI escape code
			}
		} else if b == 0x1b {
			esc = 1;
		} else if b == b'\t' {
			pos = (pos / TAB * TAB).saturating_add(TAB).min(columns - 1);
		} else if b == b'\n' {
			pos = 0;
			lines = lines.saturating_add(1);
		} else if (b >= b' ' && b <= b'~') || (b >= 0xc2 && b <= 0xf4) {
				if pos >= columns {
					pos = 1;
					lines = lines.saturating_add(1);
				} else {
					pos += 1;
				}
		} else {
			// Inside UTF-8, non-printable character, or unsupported
		}
	}

	lines
}
