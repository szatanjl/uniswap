use std::{
	fs::{DirEntry, ReadDir, read_dir},
	io::Result as IoResult,
	path::Path,
};

#[derive(Debug)]
pub struct ReadDirRecursive {
	dirs: Vec<ReadDir>,
	max_depth: Option<usize>,
}

impl Iterator for ReadDirRecursive
{

type Item = IoResult<DirEntry>;

fn next(&mut self) -> Option<Self::Item>
{
	while let Some(dir) = self.dirs.last_mut() {
		if let Some(entry) = dir.next() {
			let recurse = self.max_depth.is_none_or(|max_depth| {
				self.dirs.len() < max_depth
			});
			if recurse && let Ok(entry) = entry.as_ref() &&
			   let Ok(ft) = entry.file_type() && ft.is_dir() &&
			   let Ok(dir) = read_dir(entry.path()) {
				self.dirs.push(dir);
			}

			return Some(entry);
		}

		self.dirs.pop();
	}

	None
}

}

pub fn read_dir_recursive(
	path: &Path,
	max_depth: Option<usize>,
) -> IoResult<ReadDirRecursive>
{
	let dirs = vec![read_dir(path)?];

	Ok(ReadDirRecursive { dirs, max_depth })
}
