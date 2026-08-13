#[cfg(test)]
#[path = "../../utests/logs/path.rs"]
mod tests;

use std::{
	collections::hash_map::{Entry, HashMap},
	ffi::OsStr,
	fs::read_dir,
	io::Error as IoError,
	mem::transmute,
	path::{Path, PathBuf},
	result::Result as StdResult,
};

use alloy::primitives::Address;
use alloy_chains::NamedChain;
use thiserror::Error;

use super::log::LogType;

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
	part: Option<&'static mut [u8; 7]>,
	info: Info,
}

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct Info {
	pub chain: NamedChain,
	pub addr: Address,
	pub typ: LogType,
	pub name: &'static [u8],
	pub parts: Option<(Part, Part)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Part([u8; 7]);

#[derive(Debug)]
struct LogPathOuter {
	inner: LogPath,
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

	for path in LogPathOuter::read_dir(dir)? {
		let path = path?;
		let chain = path.inner.info.chain;
		let addr = path.inner.info.addr;
		let res = match paths.entry((chain, addr)) {
			Entry::Vacant(e) => { e.insert(path); true },
			Entry::Occupied(e) => e.into_mut().update(&path),
		};
		if !res {
			return Err(Error::NotFound(chain, addr));
		}
	}

	Ok(paths.into_values().map(|path| path.inner))
}

pub fn find_by_chain(
	dir: &Path,
	chain: NamedChain,
) -> Result<impl Iterator<Item = Self>>
{
	let mut paths = HashMap::new();

	for path in LogPathOuter::read_dir(dir)? {
		let path = path?;
		let addr = path.inner.info.addr;
		if path.inner.info.chain == chain {
			let res = match paths.entry(addr) {
				Entry::Vacant(e) => { e.insert(path); true },
				Entry::Occupied(e) => e.into_mut().update(&path),
			};
			if !res {
				return Err(Error::NotFound(chain, addr));
			}
		}
	}

	Ok(paths.into_values().map(|path| path.inner))
}

pub fn find_by_addr(
	dir: &Path,
	chain: NamedChain,
	addr: Address,
) -> Result<Self>
{
	let mut dir = LogPathOuter::read_dir(dir)?.filter(|path| {
		path.as_ref().map_or(true, |path| {
			path.inner.info.chain == chain &&
			path.inner.info.addr == addr
		})
	});

	let mut path = dir.next().ok_or(Error::NotFound(chain, addr))??;

	for other_path in dir {
		if !path.update(&other_path?) {
			return Err(Error::NotFound(chain, addr));
		}
	}

	Ok(path.inner)
}

pub fn find_by_name(
	dir: &Path,
	chain: NamedChain,
	name: &str,
) -> Result<Self>
{
	let mut dir = LogPathOuter::read_dir(dir)?.filter(|path| {
		path.as_ref().map_or(true, |path| {
			path.inner.info.chain == chain &&
			path.inner.info.name == name.as_bytes()
		})
	});

	let mut path = dir.next()
		.ok_or_else(|| Error::NotFoundByName(chain, name.into()))??;

	for other_path in dir {
		if !path.update(&other_path?) {
			return Err(Error::NotFoundByName(chain, name.into()));
		}
	}

	Ok(path.inner)
}

pub fn seek(&mut self, new_part: Part)
{
	if let (Some(part), Some(parts)) =
	       (self.part.as_mut(), self.info.parts) {
		let new_part = new_part.clamp(parts.0, parts.1);
		**part = new_part.0;
	}
}

pub fn next(&mut self)
{
	let (Some(part), Some(parts)) =
	    (self.part.as_mut(), self.info.parts.as_mut()) else {
		return;
	};

	if part[5] > b'1' || (part[5] == b'1' && part[6] == b'2') {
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

	assert!(*part != b"0000-01", "Part increment overflow");

	if **part > parts.1.0 {
		parts.1.0 = **part;
	}
}

pub fn path(&self) -> &Path
{
	&self.path
}

pub fn part(&self) -> Option<Part>
{
	self.part.as_ref().map(|part| Part(**part))
}

pub const fn info(&self) -> &Info
{
	&self.info
}

#[cfg(test)]
pub fn new(path: PathBuf) -> Option<Self>
{
	LogPathOuter::new(path)?.ok().map(|outer| outer.inner)
}

}

impl Part
{

pub const fn new(bytes: &[u8]) -> Option<Self>
{
	if let Some(array) = bytes.as_array() && is_date(*array) {
		Some(Self(*array))
	} else {
		None
	}
}

}

impl LogPathOuter
{

#[expect(clippy::filetype_is_file, reason = "Logs must be regular files")]
fn read_dir(path: &Path) -> Result<impl Iterator<Item = Result<Self>>>
{
	let dir = read_dir(path).map_err(|e| Error::Io(path.into(), e))?;

	Ok(dir.filter_map(|entry| {
		let entry = match entry {
			Ok(entry) => entry,
			Err(e) => return Some(Err(Error::Io(path.into(), e))),
		};

		match entry.file_type() {
			Ok(file_type) if file_type.is_file() => {
				Self::new(entry.path())
			},
			Ok(_) => Some(Err(Error::Corrupted(entry.path()))),
			Err(e) => Some(Err(Error::Io(entry.path(), e))),
		}
	}))
}

fn new(path: PathBuf) -> Option<Result<Self>>
{
	let fname = path.file_name().map(OsStr::as_encoded_bytes)?;
	// SAFETY: LogPath and LogPathOuter are self-referential structs.
	// Cast to 'static lifetime to turn off borrow checker.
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

	let (part, parts) = if let Some(part) = part {
		if let Some(parts) = Part::new(part) {
			// SAFETY: We modify self.path via self.part without
			// creating new PathBuf and allocating memory
			let part = unsafe { &mut *part.as_ptr().cast_mut().cast() };
			(Some(part), Some((parts, parts)))
		} else {
			return Some(Err(Error::Corrupted(path)));
		}
	} else {
		(None, None)
	};

	let info = Info { chain, addr, typ, name, parts };
	let inner = LogPath { path, part, info };

	Some(Ok(Self { inner, prefix, ext }))
}

fn update(&mut self, other: &Self) -> bool
{
	if self.prefix == other.prefix && self.ext == other.ext &&
	   let (Some(sparts), Some(oparts)) =
	       (self.inner.info.parts.as_mut(), other.inner.info.parts) {
		if oparts.0 < sparts.0 {
			sparts.0 = oparts.0;
		} else if oparts.1 > sparts.1 {
			sparts.1 = oparts.1;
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
