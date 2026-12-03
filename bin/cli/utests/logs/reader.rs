use std::{
	any::type_name,
	fs::{create_dir_all, remove_dir_all, write},
	path::{Path, PathBuf},
};

use super::{Error, LogPath, Part, Reader};

macro_rules! dir
{
	() => {{
		fn func() {}
		create_empty_dir(&func)
	}};
}

const DIR: &str = "/tmp/uniswap_utests/logs/reader";
const PREFIX: &str = "mainnet.tornado.0x47ce0c6ed5b0ce3d3a51fdb1c52dc66a7c3c2936";

const LOG_11: &str = "2019-12-16T23:12:39 Deposit 0 0x0d1c2fcf7ad5f5accfa3fe116ece332103bd698a450151afccf36a14b51b08f2 0x0039F22efB07A647557C7C5d17854CFD6D489eF3 0x47CE0C6eD5B0Ce3d3A51fdb1C52DC66a7c3c2936 # 9117802 0xb867af7e9dd4da7f92c208a3f26e61418d923872bd0a874e3b6b0f576aea3779 0x88b566ff0fa434f377d9056f176f569b7f84ba69a137e6d3681352676d723897\n";
const LOG_12: &str = "2019-12-16T23:13:57 Withdrawal 0x2e5eff2e8dbfd43c2afbcc3f6caf1bb3530c57615ef38a21e6cd1c0f587b431d 0x0039F22efB07A647557C7C5d17854CFD6D489eF3 0x0F416BC2d310A1C32bC1081cf354c15FD10d4802 33000000000000000 # 9117808 0xa0ba757539cb2e6a0c06f600c0faa608229c30d95a504ea36b2fa3eee09fcaa1 0x38739268e95694b59bc0694ce7623479338937cd3baddf00729e38011af67725\n";
const LOG_2: &str = "2020-01-01T03:59:16 Deposit 102 0x26bd970036add7060ea25ae93b1e68d0d82903eade6d718ee253b706d14086b4 0xA5975974cAc3fEfd831E42BDd2fe84cb5eE3B3De 0x47CE0C6eD5B0Ce3d3A51fdb1C52DC66a7c3c2936 # 9194054 0x9f386ddeed325a0e2cdc540161ad900c018b88603fa13837557287e786fabec8 0xd23509c273a526c2aa6f0767797b472222f1afcd61ad5c87ab2ea627f76e06ab\n";

fn create_empty_dir<T>(_: &T) -> PathBuf
{
	let dir = type_name::<T>().rsplit("::").nth(1).unwrap();
	let dir = Path::new(DIR).join(dir);

	let _ = remove_dir_all(&dir);
	create_dir_all(&dir).unwrap();

	dir
}

#[test]
fn test_reader_new()
{
	let dir = dir!();

	let path = dir.join(format!("{}.log", PREFIX));
	let res = Reader::new(LogPath::new(path.clone()).unwrap());
	assert!(matches!(res, Err(Error::Io(_, _))));

	write(&path, "").unwrap();
	Reader::new(LogPath::new(path).unwrap()).unwrap();
}

#[test]
fn test_reader_find()
{
	let dir = dir!();

	let path2 = dir.join(format!("{}.2020-01.log", PREFIX));
	write(&path2, LOG_2).unwrap();
	let path1 = dir.join(format!("{}.2019-12.log", PREFIX));
	write(&path1, LOG_11).unwrap();

	let contract = "mainnet:0x47ce0c6ed5b0ce3d3a51fdb1c52dc66a7c3c2936";
	let res = Reader::find(&dir, &[contract.into()]).unwrap();
	assert_eq!(res.len(), 1);
	assert_eq!(res[0].path.path(), path1);
}

#[test]
fn test_reader_read_and_seek()
{
	let dir = dir!();

	let path1 = dir.join(format!("{}.2019-12.log", PREFIX));
	write(&path1, format!("{}{}~ # 9120000\n", LOG_11, LOG_12)).unwrap();
	let path2 = dir.join(format!("{}.2020-01.log", PREFIX));
	write(&path2, LOG_2).unwrap();

	let mut reader = Reader::find(&dir, &[]).unwrap().remove(0);

	assert_eq!(reader.read().unwrap().unwrap().block_number, 9_117_802);
	assert_eq!(reader.read().unwrap().unwrap().block_number, 9_117_808);
	assert_eq!(reader.read().unwrap().unwrap().block_number, 9_194_054);
	assert!(reader.read().unwrap().is_none());

	reader.seek(Part::new(b"2019-11").unwrap()).unwrap();
	assert_eq!(reader.read().unwrap().unwrap().block_number, 9_117_802);
	assert_eq!(reader.read().unwrap().unwrap().block_number, 9_117_808);
	assert_eq!(reader.read().unwrap().unwrap().block_number, 9_194_054);
	assert!(reader.read().unwrap().is_none());

	reader.seek(Part::new(b"2019-12").unwrap()).unwrap();
	assert_eq!(reader.read().unwrap().unwrap().block_number, 9_117_802);
	assert_eq!(reader.read().unwrap().unwrap().block_number, 9_117_808);
	assert_eq!(reader.read().unwrap().unwrap().block_number, 9_194_054);
	assert!(reader.read().unwrap().is_none());

	reader.seek(Part::new(b"2020-01").unwrap()).unwrap();
	assert_eq!(reader.read().unwrap().unwrap().block_number, 9_194_054);
	assert!(reader.read().unwrap().is_none());

	reader.seek(Part::new(b"2020-02").unwrap()).unwrap();
	assert!(reader.read().unwrap().is_none());
}
