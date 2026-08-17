use std::{fs::{read_dir, remove_file}, io::Result as IoResult, path::Path};

pub fn remove_files_with_ext(dir: &Path, ext: &str) -> IoResult<()>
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
