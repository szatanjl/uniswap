#[cfg(test)]
#[path = "../../utests/logs/reader.rs"]
mod tests;

use std::{
	fs::File,
	io::{BufRead as _, BufReader, Error as IoError, Seek as _, SeekFrom},
	path::Path,
};

use alloy::primitives::Address;
use alloy_chains::NamedChain;

pub use super::path::{Error, Info, Part, Result};
use super::{log::Log, path::LogPath};

#[derive(Debug)]
pub struct Reader {
	path: LogPath,
	file: BufReader<File>,
}

impl Reader
{

pub fn new(mut path: LogPath) -> Result<Self>
{
	path.seek(Part::MIN);
	let fname = path.path();
	let file = File::open(fname).map_err(|e| Error::Io(fname.into(), e))?;
	let file = BufReader::new(file);

	Ok(Self { path, file })
}

pub fn find(dir: &Path, contracts: &[String]) -> Result<Vec<Self>>
{
	LogPath::find(dir, contracts)?.into_iter().map(Self::new).collect()
}

pub fn find_by_addr(dir: &Path, chain: NamedChain, addr: Address) -> Result<Self>
{
	Self::new(LogPath::find_by_addr(dir, chain, addr)?)
}

pub fn seek(&mut self, part: Part) -> Result<()>
{
	self.path.seek(part);
	let file = File::open(self.path.path()).map_err(self.err_io())?;
	self.file = BufReader::new(file);

	if part > self.path.last().unwrap_or(Part::MIN) {
		self.file.seek(SeekFrom::End(0)).map_err(self.err_io())?;
	}

	Ok(())
}

pub fn next(&mut self) -> Result<bool>
{
	if self.path.part() < self.path.last() {
		self.path.next();
		let file = File::open(self.path.path()).map_err(self.err_io())?;
		self.file = BufReader::new(file);

		Ok(true)
	} else {
		Ok(false)
	}
}

pub fn read(&mut self) -> Result<Option<Log>>
{
	let mut line = String::new();

	while line.is_empty() || line.starts_with("~ # ") {
		line.clear();
		if self.file.read_line(&mut line).map_err(self.err_io())? <= 0 &&
		   !self.next()? {
			return Ok(None);
		}
	}

	Log::new(self.path.info().addr, self.path.info().typ, &line).map(Some)
		.ok_or_else(|| Error::Corrupted(self.path.path().into()))
}

pub fn path(&self) -> &Path
{
	self.path.path()
}

pub const fn info(&self) -> &Info
{
	self.path.info()
}

pub fn part(&self) -> Option<Part>
{
	self.path.part()
}

pub fn last(&self) -> Option<Part>
{
	self.path.last()
}

fn err_io(&self) -> impl FnOnce(IoError) -> Error
{
	|err| Error::Io(self.path.path().into(), err)
}

}
