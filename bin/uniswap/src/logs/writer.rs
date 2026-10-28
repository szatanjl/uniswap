#[cfg(test)]
#[path = "../../utests/logs/writer.rs"]
mod tests;

use std::{
	fs::{File, remove_file, rename},
	io::{
		BufRead as _, BufReader, BufWriter, Read as _,
		Result as IoResult, Seek as _, SeekFrom, Write as _,
	},
	path::{Path, PathBuf},
};

use alloy::primitives::{Address, BlockNumber};
use alloy_chains::NamedChain;

pub use super::path::{Error, Info, Result};
use super::{log::Log, path::{LogPath, Part}};

#[derive(Debug)]
pub struct Writer {
	inner: WriterInner,
	file: BufWriter<File>,
}

#[derive(Debug)]
struct WriterInner {
	path: LogPath,
	last_block: BlockNumber,
}

#[derive(Debug)]
struct Tmp<'a> {
	inner: &'a mut WriterInner,
	path: PathBuf,
	file: BufWriter<File>,
	last_block: BlockNumber,
	last_marker: BlockNumber,
}

trait IoResultExt<T> {
	fn map_err_io(self, path: &Path) -> Result<T>;
}

impl Drop for Writer
{

fn drop(&mut self)
{
	if self.file.flush().is_ok() {
		let _ = self.inner.flush();
	}
}

}

impl Writer
{

pub fn new(mut path: LogPath) -> Result<Self>
{
	path.seek(Part::MAX);
	let last_block = read_last_block(path.path())?;

	let mut inner = WriterInner { path, last_block };
	inner.flush()?;
	let file = inner.create()?;

	Ok(Self { inner, file })
}

pub fn find(dir: &Path, contracts: &[String]) -> Result<Vec<Self>>
{
	LogPath::find(dir, contracts)?.into_iter().map(Self::new).collect()
}

pub fn find_by_addr(dir: &Path, chain: NamedChain, addr: Address) -> Result<Self>
{
	Self::new(LogPath::find_by_addr(dir, chain, addr)?)
}

pub fn flush(&mut self) -> Result<()>
{
	self.file.flush().map_err_io(self.inner.path.path())?;
	self.inner.flush()?;
	self.file = self.inner.create()?;

	Ok(())
}

pub fn write_log(&mut self, log: &Log) -> Result<()>
{
	writeln!(self.file, "{}", log).map_err_io(self.inner.path.path())?;

	Ok(())
}

pub fn write_marker(&mut self, block: BlockNumber) -> Result<()>
{
	writeln!(self.file, "~ # {}", block).map_err_io(self.inner.path.path())?;

	Ok(())
}

pub fn bytes_to_flush(&mut self) -> Result<u64>
{
	let pos = self.file.stream_position().map_err_io(self.inner.path.path())?;

	Ok(pos)
}

pub fn path(&self) -> &Path
{
	self.inner.path.path()
}

pub const fn info(&self) -> &Info
{
	self.inner.path.info()
}

pub fn part(&self) -> Option<Part>
{
	self.inner.path.part()
}

pub const fn last_block(&self) -> BlockNumber
{
	self.inner.last_block
}

}

impl WriterInner
{

fn flush(&mut self) -> Result<()>
{
	let newname = self.path();
	let Ok(new) = File::open(&newname) else {
		return Ok(());
	};
	let mut new = BufReader::new(new);
	let mut line = String::new();

	while new.read_line(&mut line).map_err_io(&newname)? > 0 &&
	      line.ends_with('\n') {
		let Some((_, block)) = get_part_and_block(&line) else {
			return Err(Error::Corrupted(newname));
		};
		if block > self.last_block {
			break;
		}
		line.clear();
	}
	if !line.ends_with('\n') {
		remove_file(&newname).map_err_io(&newname)?;
		return Ok(());
	}

	let logname = self.path.path().to_path_buf();
	let mut log = BufReader::new(File::open(&logname).map_err_io(&logname)?);
	let mut tmp = Tmp::create(self)?;
	let mut logline = String::new();

	while log.read_line(&mut logline).map_err_io(&logname)? > 0 {
		if !tmp.write_old(&logline)? {
			return Err(Error::Corrupted(logname));
		}
		logline.clear();
	}

	if !tmp.write_new(&line)? {
		return Err(Error::Corrupted(newname));
	}
	line.clear();

	while new.read_line(&mut line).map_err_io(&newname)? > 0 &&
	      line.ends_with('\n') {
		if !tmp.write_new(&line)? {
			return Err(Error::Corrupted(newname));
		}
		line.clear();
	}

	tmp.close()?;
	remove_file(&newname).map_err_io(&newname)?;

	Ok(())
}

fn create(&self) -> Result<BufWriter<File>>
{
	let path = self.path();
	let file = File::create_new(&path).map_err_io(&path)?;

	Ok(BufWriter::new(file))
}

fn path(&self) -> PathBuf
{
	if self.path.part().is_some() {
		self.path.path().with_extension("").with_extension("new")
	} else {
		self.path.path().with_extension("new")
	}
}

}

impl<'a> Tmp<'a>
{

fn create(inner: &'a mut WriterInner) -> Result<Self>
{
	let path = inner.path.path().with_extension("tmp");
	let file = File::create_new(&path).map_err_io(&path)?;
	let file = BufWriter::new(file);

	Ok(Self { inner, path, file, last_block: 0, last_marker: 0 })
}

fn close(mut self) -> Result<()>
{
	if self.last_marker > self.last_block {
		writeln!(self.file, "~ # {}", self.last_marker)
			.map_err_io(&self.path)?;
		self.last_block = self.last_marker;
	}

	self.rename().map_err_io(&self.path)?;

	Ok(())
}

fn write_old(&mut self, line: &str) -> Result<bool>
{
	match get_part_and_block(line) {
		None => return Ok(false),
		Some((None, block)) => self.last_marker = block,
		Some((Some(_), block)) => {
			self.file.write_all(line.as_bytes())
				.map_err_io(&self.path)?;
			self.last_block = block;
		},
	}

	Ok(true)
}

fn write_new(&mut self, line: &str) -> Result<bool>
{
	match get_part_and_block(line) {
		None => return Ok(false),
		Some((None, block)) => self.last_marker = block,
		Some((Some(part), block)) => {
			self.flush(part).map_err_io(&self.path)?;
			self.file.write_all(line.as_bytes())
				.map_err_io(&self.path)?;
			self.last_block = block;
		},
	}

	Ok(true)
}

fn flush(&mut self, part: Part) -> IoResult<()>
{
	if self.inner.path.part().unwrap_or(Part::MAX) < part {
		self.rename()?;
		self.inner.path.next();

		while self.inner.path.part().unwrap_or(Part::MAX) < part {
			self.create_empty_log()?;
			self.inner.path.next();
		}

		self.path = self.inner.path.path().with_extension("tmp");
		self.file = BufWriter::new(File::create_new(&self.path)?);
	}

	Ok(())
}

fn rename(&mut self) -> IoResult<()>
{
	self.file.flush()?;
	rename(&self.path, self.inner.path.path())?;
	self.inner.last_block = self.last_block;

	Ok(())
}

fn create_empty_log(&mut self) -> IoResult<()>
{
	let marker = self.last_marker.max(self.last_block);
	let mut file = File::create_new(&self.path)?;
	writeln!(file, "~ # {}", marker)?;
	file.flush()?;
	rename(&self.path, self.inner.path.path())?;
	self.inner.last_block = marker;

	Ok(())
}

}

impl<T> IoResultExt<T> for IoResult<T>
{

fn map_err_io(self, path: &Path) -> Result<T>
{
	self.map_err(|e| Error::Io(path.into(), e))
}

}

fn read_last_block(path: &Path) -> Result<BlockNumber>
{
	let mut file = File::open(path).map_err_io(path)?;
	let _ = file.seek(SeekFrom::End(-1023));

	let mut buf = [0; 1024];
	let mut remaining = buf.as_mut_slice();
	while let len = file.read(remaining).map_err_io(path)? && len > 0 {
		remaining = remaining.get_mut(len..).unwrap_or_default();
	}
	let remaining_len = remaining.len();

	if remaining_len > 0 &&
	   let Some(buf) = buf.get(..(buf.len() - remaining_len)) &&
	   let Ok(s) = str::from_utf8(buf) &&
	   let Some((_, block)) = get_part_and_block(s) {
		Ok(block)
	} else {
		Err(Error::Corrupted(path.into()))
	}
}

fn get_part_and_block(s: &str) -> Option<(Option<Part>, BlockNumber)>
{
	let mut s = s.rsplit('\n');
	if !s.next()?.is_empty() {
		return None;
	}

	let (s1, s2) = s.next()?.rsplit_once(" # ")?;
	let block = s2.split(' ').next()?.parse().ok()?;

	if s1 == "~" {
		return Some((None, block));
	}

	let part = Part::new(s1.as_bytes().get(..7)?)?;

	Some((Some(part), block))
}
