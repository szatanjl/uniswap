use std::{
	any::type_name,
	fs::{create_dir_all, read_to_string, remove_dir_all, write},
	io::Write as _,
	path::{Path, PathBuf},
};

use super::{
	Error, LogPath, Part, Writer, get_part_and_block, read_last_block,
	super::reader::Reader,
};

macro_rules! dir
{
	() => {{
		fn func() {}
		create_empty_dir(&func)
	}};
}

const DIR: &str = "/tmp/uniswap_utests/logs/writer";
const PREFIX: &str = "mainnet.tornado.0x47ce0c6ed5b0ce3d3a51fdb1c52dc66a7c3c2936";

const LOG_11: &str = "2019-12-16T23:12:39 Deposit 0 0x0d1c2fcf7ad5f5accfa3fe116ece332103bd698a450151afccf36a14b51b08f2 0x0039F22efB07A647557C7C5d17854CFD6D489eF3 0x47CE0C6eD5B0Ce3d3A51fdb1C52DC66a7c3c2936 # 9117802 0xb867af7e9dd4da7f92c208a3f26e61418d923872bd0a874e3b6b0f576aea3779 0x88b566ff0fa434f377d9056f176f569b7f84ba69a137e6d3681352676d723897\n";
const LOG_12: &str = "2019-12-16T23:13:57 Withdrawal 0x2e5eff2e8dbfd43c2afbcc3f6caf1bb3530c57615ef38a21e6cd1c0f587b431d 0x0039F22efB07A647557C7C5d17854CFD6D489eF3 0x0F416BC2d310A1C32bC1081cf354c15FD10d4802 33000000000000000 # 9117808 0xa0ba757539cb2e6a0c06f600c0faa608229c30d95a504ea36b2fa3eee09fcaa1 0x38739268e95694b59bc0694ce7623479338937cd3baddf00729e38011af67725\n";
const LOG_13: &str = "2019-12-17T11:52:11 Deposit 1 0x0e64ce58abcacd4dbe952fa0cca256091aa3079ead4fe5791cdec2786d046836 0xbB1332e692E701bFC0e3C19FfD4Dd619C599ea2a 0x47CE0C6eD5B0Ce3d3A51fdb1C52DC66a7c3c2936 # 9120449 0x6666c75b15116be9f4be7e2942b8fba773ec8513f541d859a064266d9e133664 0x83645c7b74a5b6778d12a137204d882340d2f294f314f27978bfa3c9bc79402e\n";
const LOG_21: &str = "2020-01-01T03:59:16 Deposit 102 0x26bd970036add7060ea25ae93b1e68d0d82903eade6d718ee253b706d14086b4 0xA5975974cAc3fEfd831E42BDd2fe84cb5eE3B3De 0x47CE0C6eD5B0Ce3d3A51fdb1C52DC66a7c3c2936 # 9194054 0x9f386ddeed325a0e2cdc540161ad900c018b88603fa13837557287e786fabec8 0xd23509c273a526c2aa6f0767797b472222f1afcd61ad5c87ab2ea627f76e06ab\n";
const LOG_22: &str = "2020-01-01T14:16:07 Deposit 103 0x1321aa2338085c9e7f8b786fb24c425eafffa9acac678a5c1f48a07927d5da78 0x9d216B80EE76e8F499701FB86Ff83Be01FE7EfBe 0x47CE0C6eD5B0Ce3d3A51fdb1C52DC66a7c3c2936 # 9196194 0xaef06299fd9f46ac1d025a86c3946b4f325a713850eb4d98545eb79acf34003d 0x8b894b5b7e7a8f19b7a7157ac2a0622d65b181af8d55da505e8c40bdd04a3e5a\n";
const LOG_23_1: &str = "2020-01-01T19:01:47 Withdrawal 0x2b3b2d7db3a72bfeaf11333a690601d694169ad360f6bdcaea95c5624ef687e1 0xaDB0F270F367C905d8d2C5F32d4Dd5abB58319d2 0xe0F87651D3B65641C0FE1B71C5fBE88236D4b2E6 14550000000000000";
const LOG_23_2: &str = "# 9197173";
const LOG_23_3: &str = "0x528bf8a68f45f9a7a512fc1d3d6208d229d7b666546b629efe1e983a4cae7714 0x03ed24c3c59afd8131a988c87b6c0af5c39ce6a81b3c7a487927c8aa3a8b9563";
const LOG_3: &str = "2020-02-01T03:02:05 Deposit 438 0x2c5da824c411b987f7e88dc4b456739b02216b39e69160b5be149a69318d19e1 0xAAf295d88958aa54ae984Fc78faB35E83978c71A 0x47CE0C6eD5B0Ce3d3A51fdb1C52DC66a7c3c2936 # 9393983 0xbdccf1f43870403bb4276ac8611eaed44f3da368c108916989e43e40d37d94a8 0x2c60d6301c07d157d2043fe2682d8eea7e881e8a4c6e8d45aef6b0f7d333a7c0\n";

fn create_empty_dir<T>(_: &T) -> PathBuf
{
	let dir = type_name::<T>().rsplit("::").nth(1).unwrap();
	let dir = Path::new(DIR).join(dir);

	let _ = remove_dir_all(&dir);
	create_dir_all(&dir).unwrap();

	dir
}

fn merge(path: &Path, s0: impl AsRef<[u8]>, s1: impl AsRef<[u8]>) -> String
{
	write(path, s0).unwrap();
	let log_path = LogPath::new(path.into()).unwrap();
	let mut writer = Writer::new(log_path).unwrap();
	writer.file.write_all(s1.as_ref()).unwrap();
	writer.flush().unwrap();

	read_to_string(writer.inner.path.path()).unwrap()
}

#[test]
fn test_get_part_and_block()
{
	let part1 = Part::new(b"2019-12").unwrap();
	let part2 = Part::new(b"2020-01").unwrap();

	assert!(get_part_and_block("").is_none());

	assert!(get_part_and_block(LOG_11.trim()).is_none());

	assert_eq!(get_part_and_block(LOG_11), Some((Some(part1), 9_117_802)));

	let s = format!("{}{}", LOG_11, LOG_12);
	assert_eq!(get_part_and_block(&s), Some((Some(part1), 9_117_808)));

	assert!(get_part_and_block(LOG_23_1).is_none());

	let s = format!("{}\n", LOG_23_1);
	assert!(get_part_and_block(&s).is_none());

	assert!(get_part_and_block(LOG_23_2).is_none());

	let s = format!(" {}", LOG_23_2);
	assert!(get_part_and_block(&s).is_none());

	let s = format!("{}\n", LOG_23_2);
	assert!(get_part_and_block(&s).is_none());

	let s = format!(" {}\n", LOG_23_2);
	assert!(get_part_and_block(&s).is_none());

	let s = format!("{} {}", LOG_23_1, LOG_23_2);
	assert!(get_part_and_block(&s).is_none());

	let s = format!("{} {}\n", LOG_23_1, LOG_23_2);
	assert_eq!(get_part_and_block(&s), Some((Some(part2), 9_197_173)));

	let s = format!("{} {} {}", LOG_23_1, LOG_23_2, LOG_23_3);
	assert!(get_part_and_block(&s).is_none());

	let s = format!("{} {} {}\n", LOG_23_1, LOG_23_2, LOG_23_3);
	assert_eq!(get_part_and_block(&s), Some((Some(part2), 9_197_173)));

	let s = format!("~ {}", LOG_23_2);
	assert!(get_part_and_block(&s).is_none());

	let s = format!("~ {}\n", LOG_23_2);
	assert_eq!(get_part_and_block(&s), Some((None, 9_197_173)));

	let s = format!("~ {} {}", LOG_23_2, LOG_23_3);
	assert!(get_part_and_block(&s).is_none());

	let s = format!("~ {} {}\n", LOG_23_2, LOG_23_3);
	assert_eq!(get_part_and_block(&s), Some((None, 9_197_173)));

	let s = format!("\n{}", LOG_11);
	assert_eq!(get_part_and_block(&s), Some((Some(part1), 9_117_802)));

	let s = format!("~ # 9110000\n{}", LOG_11);
	assert_eq!(get_part_and_block(&s), Some((Some(part1), 9_117_802)));

	let s = format!("{}~ # 9120000\n", LOG_11);
	assert_eq!(get_part_and_block(&s), Some((None, 9_120_000)));
}

#[test]
fn test_read_last_block()
{
	let dir = dir!();
	let path = &dir.join(format!("{}.log", PREFIX));

	write(path, "").unwrap();
	assert!(matches!(read_last_block(path), Err(Error::Corrupted(_))));

	write(path, "~ # 9120000").unwrap();
	assert!(matches!(read_last_block(path), Err(Error::Corrupted(_))));

	write(path, "~ # 9120000\n").unwrap();
	assert_eq!(read_last_block(path).unwrap(), 9_120_000);

	write(path, LOG_11).unwrap();
	assert_eq!(read_last_block(path).unwrap(), 9_117_802);

	write(path, format!("{}~ # 9120000\n", LOG_11)).unwrap();
	assert_eq!(read_last_block(path).unwrap(), 9_120_000);

	write(path, format!("~ # 9110000\n{}", LOG_11)).unwrap();
	assert_eq!(read_last_block(path).unwrap(), 9_117_802);

	write(path, format!("{}{}", LOG_11, LOG_12)).unwrap();
	assert_eq!(read_last_block(path).unwrap(), 9_117_808);

	write(path, format!("{}\n{}", "x".repeat(1024), LOG_11)).unwrap();
	assert_eq!(read_last_block(path).unwrap(), 9_117_802);

	let spam = "x".repeat(1023 - LOG_23_1.len() - LOG_23_2.len() - 3);
	write(path, format!("{} {} {}\n", LOG_23_1, spam, LOG_23_2)).unwrap();
	assert_eq!(read_last_block(path).unwrap(), 9_197_173);

	let spam = "x".repeat(1024 - LOG_23_1.len() - LOG_23_2.len() - 3);
	write(path, format!("{} {} {}\n", LOG_23_1, spam, LOG_23_2)).unwrap();
	assert!(matches!(read_last_block(path), Err(Error::Corrupted(_))));
}

#[test]
fn test_writer_new()
{
	let dir = dir!();

	// missing
	let path = dir.join(format!("{}.log", PREFIX));
	let res = Writer::new(LogPath::new(path.clone()).unwrap());
	assert!(matches!(res, Err(Error::Io(_, _))));

	// empty
	write(&path, "").unwrap();
	let res = Writer::new(LogPath::new(path.clone()).unwrap());
	if let Err(Error::Corrupted(path_)) = res {
		assert_eq!(path_, path);
	} else {
		panic!("Invalid result: {:?}", res);
	}

	// ok
	write(&path, "~ # 9120000\n").unwrap();
	let writer = Writer::new(LogPath::new(path.clone()).unwrap()).unwrap();
	assert_eq!(writer.last_block(), 9_120_000);

	write(path.with_extension("new"), "~ # 9130000\n").unwrap();
	let writer = Writer::new(LogPath::new(path).unwrap()).unwrap();
	assert_eq!(writer.last_block(), 9_130_000);
}

#[test]
fn test_writer_find()
{
	let dir = dir!();

	let path2 = dir.join(format!("{}.2020-01.log", PREFIX));
	write(&path2, LOG_21).unwrap();

	let path1 = dir.join(format!("{}.2019-12.log", PREFIX));
	write(&path1, LOG_11).unwrap();

	let contract = "mainnet:0x47ce0c6ed5b0ce3d3a51fdb1c52dc66a7c3c2936";
	let res = Writer::find(&dir, &[contract.into()]).unwrap();
	assert_eq!(res.len(), 1);
	assert_eq!(res[0].inner.path.path(), path2);
	assert_eq!(res[0].inner.last_block, 9_194_054);
}

#[test]
fn test_flush_without_part()
{
	let path = &dir!().join(format!("{}.log", PREFIX));

	assert_eq!(merge(path,
		format!("~ # 9110000\n{}", LOG_11),
		""),
		format!("~ # 9110000\n{}", LOG_11),
	);

	assert_eq!(merge(path,
		format!("~ # 9110000\n{}", LOG_11),
		"~ # 9110000\n"),
		format!("~ # 9110000\n{}", LOG_11),
	);

	assert_eq!(merge(path,
		format!("~ # 9110000\n{}", LOG_11),
		"~ # 9120000\n"),
		format!("{}~ # 9120000\n", LOG_11),
	);

	assert_eq!(merge(path,
		format!("{}~ # 9120000\n", LOG_11),
		""),
		format!("{}~ # 9120000\n", LOG_11),
	);

	assert_eq!(merge(path,
		format!("{}~ # 9120000\n", LOG_11),
		"~ # 9120000\n"),
		format!("{}~ # 9120000\n", LOG_11),
	);

	assert_eq!(merge(path,
		format!("{}~ # 9120000\n", LOG_11),
		"~ # 9130000\n"),
		format!("{}~ # 9130000\n", LOG_11),
	);

	assert_eq!(merge(path,
		LOG_11,
		LOG_12),
		format!("{}{}", LOG_11, LOG_12),
	);

	assert_eq!(merge(path,
		LOG_11,
		format!("{}~ # 9120000\n", LOG_12)),
		format!("{}{}~ # 9120000\n", LOG_11, LOG_12),
	);

	assert_eq!(merge(path,
		format!("{}~ # 9117803\n", LOG_11),
		LOG_12),
		format!("{}{}", LOG_11, LOG_12),
	);

	assert_eq!(merge(path,
		format!("{}~ # 9117803\n", LOG_11),
		format!("{}~ # 9120000\n", LOG_12)),
		format!("{}{}~ # 9120000\n", LOG_11, LOG_12),
	);

	assert_eq!(merge(path,
		LOG_11,
		format!("{}{}", LOG_12, LOG_13.trim())),
		format!("{}{}", LOG_11, LOG_12),
	);

	assert_eq!(merge(path,
		LOG_11,
		format!("{}{}", LOG_12, LOG_13)),
		format!("{}{}{}", LOG_11, LOG_12, LOG_13),
	);

	assert_eq!(merge(path,
		format!("{}{}", LOG_11, LOG_12),
		format!("{}{}", LOG_12, LOG_13)),
		format!("{}{}{}", LOG_11, LOG_12, LOG_13),
	);

	assert_eq!(merge(path,
		format!("{}~ # 9117803\n", LOG_11),
		format!("{}~ # 9120000\n{}~ # 9130000\n", LOG_12, LOG_13)),
		format!("{}{}{}~ # 9130000\n", LOG_11, LOG_12, LOG_13),
	);
}

#[test]
fn test_flush_with_part()
{
	let dir = dir!();
	let path1 = &dir.join(format!("{}.2019-12.log", PREFIX));
	let path2 = &dir.join(format!("{}.2020-01.log", PREFIX));

	write(path1, LOG_11).unwrap();
	let log_path = LogPath::new(path1.into()).unwrap();
	let mut writer = Writer::new(log_path).unwrap();

	write!(writer.file, "{}", LOG_12).unwrap();
	writer.flush().unwrap();
	assert_eq!(writer.inner.path.path(), path1);
	assert_eq!(read_to_string(path1).unwrap(), format!("{}{}", LOG_11, LOG_12));
	assert!(!path2.exists());

	write!(writer.file, "{}{}", LOG_12, LOG_21).unwrap();
	writer.flush().unwrap();
	assert_eq!(writer.inner.path.path(), path2);
	assert_eq!(read_to_string(path1).unwrap(), format!("{}{}", LOG_11, LOG_12));
	assert_eq!(read_to_string(path2).unwrap(), LOG_21);

	write!(writer.file, "{}{}", LOG_13, LOG_22).unwrap();
	writer.flush().unwrap();
	assert_eq!(writer.inner.path.path(), path2);
	assert_eq!(read_to_string(path1).unwrap(), format!("{}{}", LOG_11, LOG_12));
	assert_eq!(read_to_string(path2).unwrap(), format!("{}{}", LOG_21, LOG_22));
}

#[test]
fn test_flush_with_part_empty_1()
{
	let dir = dir!();
	let path1 = &dir.join(format!("{}.2019-12.log", PREFIX));
	let path2 = &dir.join(format!("{}.2020-01.log", PREFIX));

	write(path1, LOG_11).unwrap();
	let log_path = LogPath::new(path1.into()).unwrap();
	let mut writer = Writer::new(log_path).unwrap();

	writer.file.write_all(LOG_3.as_bytes()).unwrap();
	writer.flush().unwrap();
	assert_eq!(read_to_string(path2).unwrap(), "~ # 9117802\n");
}

#[test]
fn test_flush_with_part_empty_2()
{
	let dir = dir!();
	let path1 = &dir.join(format!("{}.2019-12.log", PREFIX));
	let path2 = &dir.join(format!("{}.2020-01.log", PREFIX));

	write(path1, LOG_11).unwrap();
	let log_path = LogPath::new(path1.into()).unwrap();
	let mut writer = Writer::new(log_path).unwrap();

	write!(writer.file, "{}~ # 9117809\n{}", LOG_12, LOG_3).unwrap();
	writer.flush().unwrap();
	assert_eq!(read_to_string(path2).unwrap(), "~ # 9117809\n");
}

#[test]
fn test_flush_with_part_empty_3()
{
	let dir = dir!();
	let path1 = &dir.join(format!("{}.2019-12.log", PREFIX));
	let path2 = &dir.join(format!("{}.2020-01.log", PREFIX));

	write(path1, LOG_11).unwrap();
	let log_path = LogPath::new(path1.into()).unwrap();
	let mut writer = Writer::new(log_path).unwrap();

	write!(writer.file, "~ # 9120448\n{}{}", LOG_13, LOG_3).unwrap();
	writer.flush().unwrap();
	assert_eq!(read_to_string(path2).unwrap(), "~ # 9120449\n");
}

#[test]
fn test_flush_with_part_empty_4()
{
	let dir = dir!();
	let path1 = &dir.join(format!("{}.2019-12.log", PREFIX));
	let path2 = &dir.join(format!("{}.2020-01.log", PREFIX));

	write(path1, LOG_11).unwrap();
	let log_path = LogPath::new(path1.into()).unwrap();
	let mut writer = Writer::new(log_path).unwrap();

	write!(writer.file, "~ # 9393982\n{}", LOG_3).unwrap();
	writer.flush().unwrap();
	assert_eq!(read_to_string(path2).unwrap(), "~ # 9393982\n");
}

#[test]
#[ignore = "Should never happen in practice.  This would mean that .new file got corrupted.  Wrong use of Writer i.e. in Download."]
fn test_flush_with_part_empty_5()
{
	let dir = dir!();
	let path1 = &dir.join(format!("{}.2019-12.log", PREFIX));
	let path2 = &dir.join(format!("{}.2020-01.log", PREFIX));

	write(path1, LOG_11).unwrap();
	let log_path = LogPath::new(path1.into()).unwrap();
	let mut writer = Writer::new(log_path).unwrap();

	write!(writer.file, "~ # 9393983\n{}", LOG_3).unwrap();
	writer.flush().unwrap();
	assert_eq!(read_to_string(path2).unwrap(), "~ # 9117802\n");
}

#[test]
fn test_flush_with_part_empty_6()
{
	let dir = dir!();
	let path1 = &dir.join(format!("{}.2019-12.log", PREFIX));
	let path2 = &dir.join(format!("{}.2020-01.log", PREFIX));

	write(path1, format!("{}~ # 9117803\n", LOG_11)).unwrap();
	let log_path = LogPath::new(path1.into()).unwrap();
	let mut writer = Writer::new(log_path).unwrap();

	writer.file.write_all(LOG_3.as_bytes()).unwrap();
	writer.flush().unwrap();
	assert_eq!(read_to_string(path2).unwrap(), "~ # 9117803\n");
}

#[test]
fn test_flush_with_part_empty_7()
{
	let dir = dir!();
	let path1 = &dir.join(format!("{}.2019-12.log", PREFIX));
	let path2 = &dir.join(format!("{}.2020-01.log", PREFIX));

	write(path1, format!("{}~ # 9117803\n", LOG_11)).unwrap();
	let log_path = LogPath::new(path1.into()).unwrap();
	let mut writer = Writer::new(log_path).unwrap();

	write!(writer.file, "{}~ # 9117809\n{}", LOG_12, LOG_3).unwrap();
	writer.flush().unwrap();
	assert_eq!(read_to_string(path2).unwrap(), "~ # 9117809\n");
}

#[test]
fn test_flush_with_part_empty_8()
{
	let dir = dir!();
	let path1 = &dir.join(format!("{}.2019-12.log", PREFIX));
	let path2 = &dir.join(format!("{}.2020-01.log", PREFIX));

	write(path1, format!("{}~ # 9117803\n", LOG_11)).unwrap();
	let log_path = LogPath::new(path1.into()).unwrap();
	let mut writer = Writer::new(log_path).unwrap();

	write!(writer.file, "~ # 9120448\n{}{}", LOG_13, LOG_3).unwrap();
	writer.flush().unwrap();
	assert_eq!(read_to_string(path2).unwrap(), "~ # 9120449\n");
}

#[test]
fn test_flush_with_part_empty_9()
{
	let dir = dir!();
	let path1 = &dir.join(format!("{}.2019-12.log", PREFIX));
	let path2 = &dir.join(format!("{}.2020-01.log", PREFIX));

	write(path1, format!("{}~ # 9117803\n", LOG_11)).unwrap();
	let log_path = LogPath::new(path1.into()).unwrap();
	let mut writer = Writer::new(log_path).unwrap();

	write!(writer.file, "~ # 9393982\n{}", LOG_3).unwrap();
	writer.flush().unwrap();
	assert_eq!(read_to_string(path2).unwrap(), "~ # 9393982\n");
}

#[test]
#[ignore = "Should never happen in practice.  This would mean that .new file got corrupted.  Wrong use of Writer i.e. in Download."]
fn test_flush_with_part_empty_10()
{
	let dir = dir!();
	let path1 = &dir.join(format!("{}.2019-12.log", PREFIX));
	let path2 = &dir.join(format!("{}.2020-01.log", PREFIX));

	write(path1, format!("{}~ # 9117803\n", LOG_11)).unwrap();
	let log_path = LogPath::new(path1.into()).unwrap();
	let mut writer = Writer::new(log_path).unwrap();

	write!(writer.file, "~ # 9393983\n{}", LOG_3).unwrap();
	writer.flush().unwrap();
	assert_eq!(read_to_string(path2).unwrap(), "~ # 9117803\n");
}

#[test]
fn test_reader_after_writer()
{
	let dir = dir!();

	let path = dir.join(format!("{}.2019-12.log", PREFIX));
	write(&path, LOG_11).unwrap();

	let log_path = LogPath::new(path).unwrap();
	let mut writer = Writer::new(log_path).unwrap();
	writer.file.write_all(LOG_3.as_bytes()).unwrap();
	writer.flush().unwrap();

	let contract = "mainnet:0x47ce0c6ed5b0ce3d3a51fdb1c52dc66a7c3c2936";
	let mut reader = Reader::find(&dir, &[contract.into()]).unwrap().remove(0);
	reader.seek(Part::new(b"2020-01").unwrap()).unwrap();
	let log = reader.read().unwrap().unwrap().to_string();

	assert_eq!(log, LOG_3.trim());
}
