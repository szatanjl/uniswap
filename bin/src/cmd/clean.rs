use std::{
	fs::{read_dir, remove_file},
	io::Error as IoError,
	path::Path,
	result::Result as StdResult,
};

use thiserror::Error;

#[derive(Debug, Error)]
#[error("{0}")]
pub struct Error(#[from] IoError);

pub type Result<T, E = Error> = StdResult<T, E>;

pub fn clean(dir: &Path, level: u8) -> Result<()>
{
	if level > 0 {
		remove_files_with_ext(dir, "vtm")?;
		remove_files_with_ext(dir, "tmp")?;
	}
	if level > 1 {
		remove_files_with_ext(dir, "new")?;
	}
	if level > 2 {
		remove_files_with_ext(dir, "vnw")?;
	}
	if level > 3 {
		remove_files_with_ext(dir, "ver")?;
	}

	Ok(())
}

fn remove_files_with_ext(dir: &Path, ext: &str) -> Result<()>
{
	for entry in read_dir(dir)?.flatten() {
		let path = entry.path();
		if !entry.file_type()?.is_dir() &&
		   path.extension() == Some(ext.as_ref()) {
			remove_file(path)?;
		}
	}

	Ok(())
}
