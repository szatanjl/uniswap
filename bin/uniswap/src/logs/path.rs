#[cfg(test)]
#[path = "../../utests/logs/path.rs"]
mod tests;

use std::{
	collections::hash_map::{Entry, HashMap},
	ffi::OsStr,
	io::Error as IoError,
	mem::transmute,
	path::{Path, PathBuf},
	result::Result as StdResult,
};

use alloy::primitives::Address;
use alloy_chains::NamedChain;
use chrono::{Datelike as _, NaiveDateTime};
use thiserror::Error;

use crate::fs::read_dir_recursive;
use super::log::LogType;

const READ_DIR_DEPTH: usize = 4;

#[derive(Debug, Error)]
pub enum Error {
	#[error("Filesystem error: {0}: {1}")]
	Io(PathBuf, IoError),
	#[error("Log file not found: {0}")]
	Invalid(String),
	#[error("Log file not found: {0}:{1}")]
	NotFound(NamedChain, Address),
	#[error("Log file not found: {0}:{1}")]
	NotFoundByName(NamedChain, String),
	#[error("Log file corrupted: {0}")]
	Corrupted(PathBuf),
}

pub type Result<T, E = Error> = StdResult<T, E>;

#[derive(Debug)]
pub struct LogPath {
	path: PathBuf,
	parts: Option<Parts>,
	info: Info,
}

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct Info {
	pub chain: NamedChain,
	pub addr: Address,
	pub typ: LogType,
	pub name: &'static [u8],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Part([u8; 7]);

#[derive(Debug, PartialEq, Eq, Hash)]
struct Parts {
	current: &'static mut [u8; 7],
	first: Part,
	last: Part,
}

#[derive(Debug)]
struct LogPathBuilder {
	log_path: LogPath,
	prefix: &'static [u8],
	ext: &'static [u8],
}

impl LogPath
{

pub fn find(dir: &Path, contracts: &[String]) -> Result<Vec<Self>>
{
	if contracts.is_empty() {
		return Ok(Self::find_all(dir)?.collect());
	}

	let mut paths = Vec::new();

	for contract in contracts {
		let mut s = contract.split(':');
		match (s.next().map(str::parse), s.next(), s.next()) {
			(Some(Ok(chain)), None, None) => {
				paths.extend(Self::find_by_chain(dir, chain)?);
			},
			(Some(Ok(chain)), Some(name), None) => {
				let path = name.parse().map_or_else(
					|_| Self::find_by_name(dir, chain, name),
					|addr| Self::find_by_addr(dir, chain, addr),
				)?;
				paths.push(path);
			},
			_ => return Err(Error::Invalid(contract.clone())),
		}
	}

	paths.sort_unstable_by_key(|path| (path.info.chain, path.info.addr));
	paths.dedup_by_key(|path| (path.info.chain, path.info.addr));

	Ok(paths)
}

pub fn find_all(dir: &Path) -> Result<impl Iterator<Item = Self>>
{
	let mut paths = HashMap::new();

	for path in LogPathBuilder::from_dir(dir)? {
		let path = path?;
		let chain = path.log_path.info.chain;
		let addr = path.log_path.info.addr;
		let res = match paths.entry((chain, addr)) {
			Entry::Vacant(e) => { e.insert(path); true },
			Entry::Occupied(e) => e.into_mut().update(&path),
		};
		if !res {
			return Err(Error::NotFound(chain, addr));
		}
	}

	Ok(paths.into_values().map(|path| path.log_path))
}

pub fn find_by_chain(
	dir: &Path,
	chain: NamedChain,
) -> Result<impl Iterator<Item = Self>>
{
	let mut paths = HashMap::new();

	for path in LogPathBuilder::from_dir(dir)? {
		let path = path?;
		let addr = path.log_path.info.addr;
		if path.log_path.info.chain == chain {
			let res = match paths.entry(addr) {
				Entry::Vacant(e) => { e.insert(path); true },
				Entry::Occupied(e) => e.into_mut().update(&path),
			};
			if !res {
				return Err(Error::NotFound(chain, addr));
			}
		}
	}

	Ok(paths.into_values().map(|path| path.log_path))
}

pub fn find_by_addr(
	dir: &Path,
	chain: NamedChain,
	addr: Address,
) -> Result<Self>
{
	let mut dir = LogPathBuilder::from_dir(dir)?.filter(|path| {
		path.as_ref().map_or(true, |path| {
			path.log_path.info.chain == chain &&
			path.log_path.info.addr == addr
		})
	});

	let mut path = dir.next().ok_or(Error::NotFound(chain, addr))??;

	for other_path in dir {
		if !path.update(&other_path?) {
			return Err(Error::NotFound(chain, addr));
		}
	}

	Ok(path.log_path)
}

pub fn find_by_name(
	dir: &Path,
	chain: NamedChain,
	name: &str,
) -> Result<Self>
{
	let mut dir = LogPathBuilder::from_dir(dir)?.filter(|path| {
		path.as_ref().map_or(true, |path| {
			path.log_path.info.chain == chain &&
			path.log_path.info.name == name.as_bytes()
		})
	});

	let mut path = dir.next()
		.ok_or_else(|| Error::NotFoundByName(chain, name.into()))??;

	for other_path in dir {
		if !path.update(&other_path?) {
			return Err(Error::NotFoundByName(chain, name.into()));
		}
	}

	Ok(path.log_path)
}

pub fn seek(&mut self, part: Part)
{
	if let Some(parts) = self.parts.as_mut() {
		let part = part.clamp(parts.first, parts.last);
		*parts.current = part.0;
	}
}

pub fn next(&mut self)
{
	let Some(parts) = self.parts.as_mut() else {
		return;
	};
	let part = &mut *parts.current;

	assert!(*part < *b"9999-12", "Part increment overflow");

	if part[5] > b'1' || (part[5] == b'1' && part[6] >= b'2') {
		part[5] = b'0';
		part[6] = b'1';
		for d in part[0..=3].iter_mut().rev() {
			*d += 1;
			if *d <= b'9' {
				break;
			}
			*d = b'0';
		}
	} else if part[6] >= b'9' {
		part[5] = b'1';
		part[6] = b'0';
	} else {
		part[6] += 1;
	}

	if *part > parts.last.0 {
		parts.last.0 = *part;
	}
}

pub fn path(&self) -> &Path
{
	&self.path
}

pub const fn info(&self) -> &Info
{
	&self.info
}

pub fn part(&self) -> Option<Part>
{
	self.parts.as_ref().map(|parts| Part(*parts.current))
}

pub fn last(&self) -> Option<Part>
{
	self.parts.as_ref().map(|parts| parts.last)
}

#[cfg(test)]
pub fn new(path: PathBuf) -> Option<Self>
{
	LogPathBuilder::new(path)?.ok().map(|outer| outer.log_path)
}

}

impl PartialEq<NaiveDateTime> for Part
{

fn eq(&self, other: &NaiveDateTime) -> bool
{
	let year = i32::from(self.0[0] - b'0') * 1000 +
	           i32::from(self.0[1] - b'0') * 100 +
	           i32::from(self.0[2] - b'0') * 10 +
	           i32::from(self.0[3] - b'0');
	let month = u32::from(self.0[5] - b'0') * 10 +
	            u32::from(self.0[6] - b'0');

	year == other.year() && month == other.month()
}

}

impl TryFrom<NaiveDateTime> for Part
{

type Error = ();

#[expect(
	clippy::as_conversions, clippy::cast_possible_truncation,
	clippy::cast_sign_loss, clippy::modulo_arithmetic,
	reason = "TODO",
)]
fn try_from(datetime: NaiveDateTime) -> Result<Self, Self::Error>
{
	let year = datetime.year();
	let month = datetime.month();

	if year < 0 || year > 9999 || month < 1 || month > 12 {
		return Err(());
	}

	let buf = [
		b'0' + (year / 1000 % 10) as u8,
		b'0' + (year / 100 % 10) as u8,
		b'0' + (year / 10 % 10) as u8,
		b'0' + (year % 10) as u8,
		b'-',
		b'0' + (month / 10) as u8,
		b'0' + (month % 10) as u8,
	];

	Ok(Self(buf))
}

}

impl Part
{

pub const MIN: Self = Self(*b"0000-01");
pub const MAX: Self = Self(*b"9999-12");

pub const fn new(bytes: &[u8]) -> Option<Self>
{
	if let Some(array) = bytes.as_array() && is_date(*array) {
		Some(Self(*array))
	} else {
		None
	}
}

pub fn as_str(&self) -> &str
{
	// SAFETY: Part is always valid UTF-8
	unsafe { str::from_utf8(&self.0).unwrap_unchecked() }
}

}

impl LogPathBuilder
{

fn new(path: PathBuf) -> Option<Result<Self>>
{
	let fname = path.file_name().map(OsStr::as_encoded_bytes)?;
	// SAFETY: LogPath and LogPathBuilder are self-referential structs.
	// Cast to 'static lifetime to trick borrow checker.
	let fname: &'static [u8] = unsafe { transmute(fname) };

	let mut s = fname.split(|b| *b == b'.');
	let (
		(Some(chain), Some(name), Some(addr), part @ Some(_), Some(ext @ b"log"), None) |
		(Some(chain), Some(name), Some(addr), Some(ext @ b"log"), part @ None, None)
	) = (s.next(), s.next(), s.next(), s.next(), s.next(), s.next()) else {
		return None;
	};

	let prefix = fname.get(..(chain.len() + name.len() + addr.len() + 2))?;
	let chain = str::from_utf8(chain).ok()?.parse().ok()?;
	let addr = str::from_utf8(addr).ok()?.parse().ok()?;

	let typ = name.split(|b| *b == b'-').next()
		.map(|typ| str::from_utf8(typ).map(str::parse));
	let Some(Ok(Ok(typ))) = typ else {
		return Some(Err(Error::Corrupted(path)));
	};

	let parts = if let Some(current) = part {
		if let Some(part) = Part::new(current) {
			// SAFETY: We modify self.path via self.parts without
			// creating new PathBuf and allocating memory
			let current = unsafe {
				&mut *current.as_ptr().cast_mut().cast()
			};
			Some(Parts { current, first: part, last: part })
		} else {
			return Some(Err(Error::Corrupted(path)));
		}
	} else {
		None
	};

	let info = Info { chain, addr, typ, name };
	let log_path = LogPath { path, parts, info };

	Some(Ok(Self { log_path, prefix, ext }))
}

#[expect(clippy::filetype_is_file, reason = "Logs must be regular files")]
fn from_dir(path: &Path) -> Result<impl Iterator<Item = Result<Self>>>
{
	let dir = read_dir_recursive(path, Some(READ_DIR_DEPTH))
		.map_err(|e| Error::Io(path.into(), e))?;

	Ok(dir.filter_map(|entry| {
		let entry = match entry {
			Ok(entry) => entry,
			Err(e) => return Some(Err(Error::Io(path.into(), e))),
		};

		match entry.file_type() {
			Ok(file_type) if file_type.is_file() => {
				Self::new(entry.path())
			},
			Ok(_) => None,
			Err(e) => Some(Err(Error::Io(entry.path(), e))),
		}
	}))
}

fn update(&mut self, other: &Self) -> bool
{
	if self.prefix == other.prefix && self.ext == other.ext &&
	   let (Some(sparts), Some(oparts)) =
	       (self.log_path.parts.as_mut(), other.log_path.parts.as_ref()) {
		if oparts.first < sparts.first {
			sparts.first = oparts.first;
		} else if oparts.last > sparts.last {
			sparts.last = oparts.last;
		} else {
			// Do not modify anything
		}

		true
	} else {
		false
	}
}

}

const fn is_date(s: [u8; 7]) -> bool
{
	s[0].is_ascii_digit() && s[1].is_ascii_digit() &&
	s[2].is_ascii_digit() && s[3].is_ascii_digit() &&
	s[4] == b'-' && (
		(s[5] == b'0' && s[6] >= b'1' && s[6] <= b'9') ||
		(s[5] == b'1' && s[6] >= b'0' && s[6] <= b'2')
	)
}
