use std::{
	any::type_name,
	fs::{File, create_dir_all, remove_dir_all, remove_file},
	path::{Path, PathBuf},
};

use alloy::primitives::{Address, address};
use alloy_chains::NamedChain;

use super::{Error, LogPath, LogPathBuilder, Part, is_date};

macro_rules! dir
{
	() => {{
		fn func() {}
		Log::with_dir(&func)
	}};
}

const DIR: &str = "/tmp/uniswap_utests/logs/path";
const CHAIN: NamedChain = NamedChain::Mainnet;
const ADDR: Address = address!("0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2");

const WRONG_DIR: &str = "/tmp/uniswap_utests/logs/path/wrong_dir";
const WRONG_CHAIN: NamedChain = NamedChain::Arbitrum;
const WRONG_ADDR: Address = address!("0x82aF49447D8a07e3bd95BD0d56f35241523fBab1");

#[derive(Debug, Clone)]
struct Log<'a> {
	dir: PathBuf,
	chain: &'a str,
	typ: &'a str,
	name: Option<&'a str>,
	addr: &'a str,
	part: Option<&'a str>,
	ext: &'a str,
}

impl Log<'_>
{

fn new() -> Self
{
	Self {
		dir: PathBuf::new(),
		chain: "mainnet",
		typ: "tornado",
		name: None,
		addr: "0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2",
		part: None,
		ext: "log",
	}
}

fn with_dir<T>(_: &T) -> Self
{
	let dir = type_name::<T>().rsplit("::").nth(1).unwrap();
	let dir = Path::new(DIR).join(dir);

	let _ = remove_dir_all(&dir);
	create_dir_all(&dir).unwrap();

	Self { dir, ..Self::new() }
}

fn create(&self, mut log: Self) -> Self
{
	log.dir = self.dir.clone();
	File::create_new(log.path()).unwrap();

	log
}

fn remove(self)
{
	remove_file(self.path()).unwrap();
}

fn assert(&self) -> bool
{
	let chain: NamedChain = self.chain.parse().unwrap();
	let typ = self.typ.parse().unwrap();
	let addr: Address = self.addr.parse().unwrap();
	let part = self.part.map(|part| *part.as_bytes().as_array().unwrap());

	let name = self.name.map_or_else(
		|| self.typ.into(),
		|name| format!("{}-{}", typ, name),
	);

	let Some(Ok(builder)) = LogPathBuilder::new(self.path().into()) else {
		return false;
	};

	builder.log_path.path == self.path() &&
	builder.log_path.parts.as_ref().map(|parts| *parts.current) == part &&
	builder.log_path.parts.as_ref().map(|parts| parts.first.0) == part &&
	builder.log_path.parts.as_ref().map(|parts| parts.last.0) == part &&
	builder.log_path.info.chain == chain &&
	builder.log_path.info.addr == addr &&
	builder.log_path.info.typ == typ &&
	builder.log_path.info.name == name.as_bytes() &&
	builder.prefix == self.prefix().as_bytes() &&
	builder.ext == self.ext.as_bytes()
}

fn path(&self) -> String
{
	let prefix = self.dir.join(self.prefix());
	let prefix = prefix.to_str().unwrap();

	self.part.map_or_else(
		|| format!("{}.{}", prefix, self.ext),
		|part| format!("{}.{}.{}", prefix, part, self.ext),
	)
}

fn prefix(&self) -> String
{
	self.name.map_or_else(
		|| format!("{}.{}.{}", self.chain, self.typ, self.addr),
		|name| format!("{}.{}-{}.{}", self.chain, self.typ, name, self.addr),
	)
}

}

fn sort_paths(mut log_paths: Vec<LogPath>) -> Vec<PathBuf>
{
	log_paths.sort_unstable_by_key(|log_path| {
		(log_path.info.chain, log_path.info.addr)
	});

	log_paths.into_iter().map(|log_path| log_path.path).collect()
}

#[test]
fn test_is_date()
{
	assert!(!is_date(*b"2020-00"));
	assert!(is_date(*b"2020-09"));
	assert!(is_date(*b"2020-10"));
	assert!(is_date(*b"2020-12"));
	assert!(!is_date(*b"2020-13"));
	assert!(!is_date(*b"2020-19"));
	assert!(!is_date(*b"2020-20"));
	assert!(!is_date(*b"2020-99"));
	assert!(!is_date(*b"2020.01"));
}

#[test]
fn test_log_path_builder_1()
{
	assert!(LogPathBuilder::new("".into()).is_none());
	assert!(LogPathBuilder::new("/".into()).is_none());
	assert!(LogPathBuilder::new("mainnet.log".into()).is_none());
	assert!(LogPathBuilder::new("mainnet.tornado.log".into()).is_none());
	let fname = "mainnet.tornado.0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2.logs";
	assert!(LogPathBuilder::new(fname.into()).is_none());
	let fname = "mainnet.tornado.0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2.2020.log";
	assert!(matches!(LogPathBuilder::new(fname.into()), Some(Err(Error::Corrupted(_)))));
	let fname = "mainnet.tornado.0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2.2020-00.log";
	assert!(matches!(LogPathBuilder::new(fname.into()), Some(Err(Error::Corrupted(_)))));
	let fname = "mainnet.tornado.0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2.2020-01.ext.log";
	assert!(LogPathBuilder::new(fname.into()).is_none());
}

#[test]
fn test_log_path_builder_2()
{
	assert!(Log::new().assert());

	assert!(Log { name: Some("name"), ..Log::new() }.assert());

	assert!(Log { name: Some("name-name"), ..Log::new() }.assert());

	assert!(Log { part: Some("2020-01"), ..Log::new() }.assert());

	assert!(Log {
		name: Some("name"),
		part: Some("2020-01"),
		..Log::new()
	}.assert());

	assert!(Log {
		name: Some("name-name"),
		part: Some("2020-01"),
		..Log::new()
	}.assert());

	assert!(Log {
		dir: "logs".into(),
		name: Some("name"),
		addr: "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2",
		part: Some("2020-01"),
		..Log::new()
	}.assert());
}

#[test]
fn test_log_path_builder_3()
{
	let path = Log::new().path().into();
	let addr_lowercase = LogPathBuilder::new(path).unwrap().unwrap().log_path.info.addr;

	let addr = ADDR.to_string();
	let path = Log { addr: &addr, ..Log::new() }.path().into();
	let addr_cksum = LogPathBuilder::new(path).unwrap().unwrap().log_path.info.addr;

	assert_eq!(addr_lowercase, addr_cksum);
}

#[test]
fn test_log_path_find_by_addr_without_part()
{
	let dir = dir!();

	let log = dir.create(Log::new());
	let log_path = LogPath::find_by_addr(&dir.dir, CHAIN, ADDR).unwrap();
	assert_eq!(log_path.path, log.path());

	dir.create(Log { ext: "logs", ..Log::new() });
	let log_path = LogPath::find_by_addr(&dir.dir, CHAIN, ADDR).unwrap();
	assert_eq!(log_path.path, log.path());
}

#[test]
fn test_log_path_find_by_addr_with_part()
{
	let dir = dir!();

	let log = dir.create(Log { part: Some("2020-01"), ..Log::new() });
	let log_path = LogPath::find_by_addr(&dir.dir, CHAIN, ADDR).unwrap();
	assert_eq!(log_path.path, log.path());

	dir.create(Log { part: Some("2020-01"), ext: "logs", ..Log::new() });
	let log_path = LogPath::find_by_addr(&dir.dir, CHAIN, ADDR).unwrap();
	assert_eq!(log_path.path, log.path());
}

#[test]
fn test_log_path_find_by_addr_errors()
{
	let dir = dir!();

	// ok
	let log = dir.create(Log::new());
	let log_path = LogPath::find_by_addr(&dir.dir, CHAIN, ADDR).unwrap();
	assert_eq!(log_path.path, log.path());

	// wrong dir
	let res = LogPath::find_by_addr(Path::new(WRONG_DIR), CHAIN, ADDR);
	assert!(matches!(res, Err(Error::Io(_, _))));

	// wrong chain
	let res = LogPath::find_by_addr(&dir.dir, WRONG_CHAIN, ADDR);
	assert!(matches!(res, Err(Error::NotFound(WRONG_CHAIN, ADDR))));

	// wrong addr
	let res = LogPath::find_by_addr(&dir.dir, CHAIN, WRONG_ADDR);
	assert!(matches!(res, Err(Error::NotFound(CHAIN, WRONG_ADDR))));

	// conflicting chain
	let log2 = dir.create(Log { chain: "ethlive", ..Log::new() });
	let res = LogPath::find_by_addr(&dir.dir, CHAIN, ADDR);
	assert!(matches!(res, Err(Error::NotFound(CHAIN, ADDR))));
	log2.remove();

	// conflicting typ
	let log2 = dir.create(Log { typ: "uniswap3", ..Log::new() });
	let res = LogPath::find_by_addr(&dir.dir, CHAIN, ADDR);
	assert!(matches!(res, Err(Error::NotFound(CHAIN, ADDR))));
	log2.remove();

	// conflicting name
	let log2 = dir.create(Log { name: Some("name"), ..Log::new() });
	let res = LogPath::find_by_addr(&dir.dir, CHAIN, ADDR);
	assert!(matches!(res, Err(Error::NotFound(CHAIN, ADDR))));
	log2.remove();

	// conflicting addr
	let addr = ADDR.to_string();
	let log2 = dir.create(Log { addr: &addr, ..Log::new() });
	let res = LogPath::find_by_addr(&dir.dir, CHAIN, ADDR);
	assert!(matches!(res, Err(Error::NotFound(CHAIN, ADDR))));
	log2.remove();

	// conflicting part
	let log2 = dir.create(Log { part: Some("2020-01"), ..Log::new() });
	let res = LogPath::find_by_addr(&dir.dir, CHAIN, ADDR);
	assert!(matches!(res, Err(Error::NotFound(CHAIN, ADDR))));
	log2.remove();

	// wrong ext 1
	let log2 = dir.create(Log { ext: "logs", ..Log::new() });
	let log_path = LogPath::find_by_addr(&dir.dir, CHAIN, ADDR).unwrap();
	assert_eq!(log_path.path, log.path());

	// wrong ext 2
	let _path = log.path();
	log.remove();
	let res = LogPath::find_by_addr(&dir.dir, CHAIN, ADDR);
	assert!(matches!(res, Err(Error::NotFound(CHAIN, ADDR))));
	log2.remove();

	// TODO: wrong file type
	//create_dir_all(path).unwrap();
	//let res = LogPath::find_by_addr(&dir.dir, CHAIN, ADDR);
	//assert!(matches!(res, Err(Error::Corrupted(_))));
}

#[test]
fn test_log_path_find_by_addr_first_and_last()
{
	let dir = dir!();

	let log = dir.create(Log { part: Some("2020-01"), ..Log::new() });
	let log_path = LogPath::find_by_addr(&dir.dir, CHAIN, ADDR).unwrap();
	let parts = log_path.parts.unwrap();
	assert_eq!(log_path.path, log.path());
	assert_eq!(parts.first.0, *b"2020-01");
	assert_eq!(parts.last.0, *b"2020-01");

	dir.create(Log { part: Some("2020-02"), ..Log::new() });
	let log_path = LogPath::find_by_addr(&dir.dir, CHAIN, ADDR).unwrap();
	let parts = log_path.parts.unwrap();
	assert_eq!(parts.first.0, *b"2020-01");
	assert_eq!(parts.last.0, *b"2020-02");

	dir.create(Log { part: Some("2020-04"), ..Log::new() });
	let log_path = LogPath::find_by_addr(&dir.dir, CHAIN, ADDR).unwrap();
	let parts = log_path.parts.unwrap();
	assert_eq!(parts.first.0, *b"2020-01");
	assert_eq!(parts.last.0, *b"2020-04");

	dir.create(Log { part: Some("2020-03"), ..Log::new() });
	let log_path = LogPath::find_by_addr(&dir.dir, CHAIN, ADDR).unwrap();
	let parts = log_path.parts.unwrap();
	assert_eq!(parts.first.0, *b"2020-01");
	assert_eq!(parts.last.0, *b"2020-04");

	dir.create(Log { part: Some("2019-12"), ..Log::new() });
	let log_path = LogPath::find_by_addr(&dir.dir, CHAIN, ADDR).unwrap();
	let parts = log_path.parts.unwrap();
	assert_eq!(parts.first.0, *b"2019-12");
	assert_eq!(parts.last.0, *b"2020-04");

	// conflicting part
	dir.create(Log::new());
	let res = LogPath::find_by_addr(&dir.dir, CHAIN, ADDR);
	assert!(matches!(res, Err(Error::NotFound(CHAIN, ADDR))));
}

#[test]
fn test_log_path_find_by_name_without_part()
{
	let dir = dir!();

	let log = dir.create(Log::new());
	let log_path = LogPath::find_by_name(&dir.dir, CHAIN, "tornado").unwrap();
	assert_eq!(log_path.path, log.path());

	dir.create(Log { ext: "logs", ..Log::new() });
	let log_path = LogPath::find_by_name(&dir.dir, CHAIN, "tornado").unwrap();
	assert_eq!(log_path.path, log.path());
}

#[test]
fn test_log_path_find_by_name_with_part()
{
	let dir = dir!();

	let log = dir.create(Log { part: Some("2020-01"), ..Log::new() });
	let log_path = LogPath::find_by_name(&dir.dir, CHAIN, "tornado").unwrap();
	assert_eq!(log_path.path, log.path());

	dir.create(Log { part: Some("2020-01"), ext: "logs", ..Log::new() });
	let log_path = LogPath::find_by_name(&dir.dir, CHAIN, "tornado").unwrap();
	assert_eq!(log_path.path, log.path());
}

#[test]
fn test_log_path_find_by_name_errors()
{
	let dir = dir!();

	// ok
	let log = dir.create(Log::new());
	let log_path = LogPath::find_by_name(&dir.dir, CHAIN, "tornado").unwrap();
	assert_eq!(log_path.path, log.path());

	// wrong dir
	let res = LogPath::find_by_name(Path::new(WRONG_DIR), CHAIN, "tornado");
	assert!(matches!(res, Err(Error::Io(_, _))));

	// wrong chain
	let res = LogPath::find_by_name(&dir.dir, WRONG_CHAIN, "tornado");
	if let Err(Error::NotFoundByName(WRONG_CHAIN, name)) = res {
		assert_eq!(name, "tornado");
	} else {
		panic!("Invalid result: {:?}", res);
	}

	// wrong name
	let res = LogPath::find_by_name(&dir.dir, CHAIN, "tornado-1");
	if let Err(Error::NotFoundByName(CHAIN, name)) = res {
		assert_eq!(name, "tornado-1");
	} else {
		panic!("Invalid result: {:?}", res);
	}

	// conflicting chain
	let log2 = dir.create(Log { chain: "ethlive", ..Log::new() });
	let res = LogPath::find_by_name(&dir.dir, CHAIN, "tornado");
	if let Err(Error::NotFoundByName(CHAIN, name)) = res {
		assert_eq!(name, "tornado");
	} else {
		panic!("Invalid result: {:?}", res);
	}
	log2.remove();

	// conflicting typ
	let log2 = dir.create(Log { typ: "uniswap3", ..Log::new() });
	let log_path = LogPath::find_by_name(&dir.dir, CHAIN, "tornado").unwrap();
	assert_eq!(log_path.path, log.path());
	log2.remove();

	// conflicting name
	let log2 = dir.create(Log { name: Some("name"), ..Log::new() });
	let log_path = LogPath::find_by_name(&dir.dir, CHAIN, "tornado").unwrap();
	assert_eq!(log_path.path, log.path());
	log2.remove();

	// conflicting addr
	let addr = ADDR.to_string();
	let log2 = dir.create(Log { addr: &addr, ..Log::new() });
	let res = LogPath::find_by_name(&dir.dir, CHAIN, "tornado");
	if let Err(Error::NotFoundByName(CHAIN, name)) = res {
		assert_eq!(name, "tornado");
	} else {
		panic!("Invalid result: {:?}", res);
	}
	log2.remove();

	// conflicting part
	let log2 = dir.create(Log { part: Some("2020-01"), ..Log::new() });
	let res = LogPath::find_by_name(&dir.dir, CHAIN, "tornado");
	if let Err(Error::NotFoundByName(CHAIN, name)) = res {
		assert_eq!(name, "tornado");
	} else {
		panic!("Invalid result: {:?}", res);
	}
	log2.remove();

	// wrong ext 1
	let log2 = dir.create(Log { ext: "logs", ..Log::new() });
	let log_path = LogPath::find_by_name(&dir.dir, CHAIN, "tornado").unwrap();
	assert_eq!(log_path.path, log.path());

	// wrong ext 2
	let _path = log.path();
	log.remove();
	let res = LogPath::find_by_name(&dir.dir, CHAIN, "tornado");
	if let Err(Error::NotFoundByName(CHAIN, name)) = res {
		assert_eq!(name, "tornado");
	} else {
		panic!("Invalid result: {:?}", res);
	}
	log2.remove();

	// wrong addr
	let log2 = dir.create(Log { addr: "0xff", ..Log::new() });
	let res = LogPath::find_by_name(&dir.dir, CHAIN, "tornado");
	if let Err(Error::NotFoundByName(CHAIN, name)) = res {
		assert_eq!(name, "tornado");
	} else {
		panic!("Invalid result: {:?}", res);
	}
	log2.remove();

	// TODO: wrong file type
	//create_dir_all(&path).unwrap();
	//let res = LogPath::find_by_name(&dir.dir, CHAIN, "tornado");
	//assert!(matches!(res, Err(Error::Corrupted(_))));
}

#[test]
fn test_log_path_find_by_name_first_and_last()
{
	let dir = dir!();

	let log = dir.create(Log { part: Some("2020-01"), ..Log::new() });
	let log_path = LogPath::find_by_name(&dir.dir, CHAIN, "tornado").unwrap();
	let parts = log_path.parts.unwrap();
	assert_eq!(log_path.path, log.path());
	assert_eq!(parts.first.0, *b"2020-01");
	assert_eq!(parts.last.0, *b"2020-01");

	dir.create(Log { part: Some("2020-02"), ..Log::new() });
	let log_path = LogPath::find_by_name(&dir.dir, CHAIN, "tornado").unwrap();
	let parts = log_path.parts.unwrap();
	assert_eq!(parts.first.0, *b"2020-01");
	assert_eq!(parts.last.0, *b"2020-02");

	dir.create(Log { part: Some("2020-04"), ..Log::new() });
	let log_path = LogPath::find_by_name(&dir.dir, CHAIN, "tornado").unwrap();
	let parts = log_path.parts.unwrap();
	assert_eq!(parts.first.0, *b"2020-01");
	assert_eq!(parts.last.0, *b"2020-04");

	dir.create(Log { part: Some("2020-03"), ..Log::new() });
	let log_path = LogPath::find_by_name(&dir.dir, CHAIN, "tornado").unwrap();
	let parts = log_path.parts.unwrap();
	assert_eq!(parts.first.0, *b"2020-01");
	assert_eq!(parts.last.0, *b"2020-04");

	dir.create(Log { part: Some("2019-12"), ..Log::new() });
	let log_path = LogPath::find_by_name(&dir.dir, CHAIN, "tornado").unwrap();
	let parts = log_path.parts.unwrap();
	assert_eq!(parts.first.0, *b"2019-12");
	assert_eq!(parts.last.0, *b"2020-04");

	// conflicting part
	dir.create(Log::new());
	let res = LogPath::find_by_name(&dir.dir, CHAIN, "tornado");
	if let Err(Error::NotFoundByName(CHAIN, name)) = res {
		assert_eq!(name, "tornado");
	} else {
		panic!("Invalid result: {:?}", res);
	}
}

#[test]
fn test_log_path_find_by_chain_errors()
{
	let dir = dir!();
	let pool = dir.create(Log {
		typ: "uniswap3",
		addr: "0x15d34aaf54267db7d7c367839aaf71a00a2c6a65",
		..Log::new()
	});
	let tornado1 = dir.create(Log {
		addr: "0x82af49447d8a07e3bd95bd0d56f35241523fbab1",
		..Log::new()
	});
	let tornado2 = dir.create(Log {
		addr: "0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2",
		..Log::new()
	});
	let paths = [pool.path(), tornado1.path(), tornado2.path()];

	// ok
	let log_paths = LogPath::find_by_chain(&dir.dir, CHAIN).unwrap().collect();
	assert_eq!(sort_paths(log_paths), &paths);

	// wrong dir
	let res = LogPath::find_by_chain(Path::new(WRONG_DIR), CHAIN);
	assert!(matches!(res, Err(Error::Io(_, _))));

	// wrong chain
	let mut log_paths = LogPath::find_by_chain(&dir.dir, WRONG_CHAIN).unwrap();
	assert!(log_paths.next().is_none());

	// invalid addr
	let log = dir.create(Log { addr: "0xff", ..Log::new() });
	let log_paths = LogPath::find_by_chain(&dir.dir, CHAIN).unwrap().collect();
	assert_eq!(sort_paths(log_paths), &paths);
	log.remove();

	// conflicting chain
	let log = dir.create(Log { chain: "ethlive", ..Log::new() });
	let res = LogPath::find_by_chain(&dir.dir, CHAIN);
	assert!(matches!(res, Err(Error::NotFound(CHAIN, ADDR))));
	log.remove();

	// conflicting typ
	let log = dir.create(Log { typ: "uniswap3", ..Log::new() });
	let res = LogPath::find_by_chain(&dir.dir, CHAIN);
	assert!(matches!(res, Err(Error::NotFound(CHAIN, ADDR))));
	log.remove();

	// conflicting name
	let log = dir.create(Log { name: Some("name"), ..Log::new() });
	let res = LogPath::find_by_chain(&dir.dir, CHAIN);
	assert!(matches!(res, Err(Error::NotFound(CHAIN, ADDR))));
	log.remove();

	// conflicting addr
	let addr = ADDR.to_string();
	let log = dir.create(Log { addr: &addr, ..Log::new() });
	let res = LogPath::find_by_chain(&dir.dir, CHAIN);
	assert!(matches!(res, Err(Error::NotFound(CHAIN, ADDR))));
	log.remove();

	// conflicting part
	let log = dir.create(Log { part: Some("2020-01"), ..Log::new() });
	let res = LogPath::find_by_chain(&dir.dir, CHAIN);
	assert!(matches!(res, Err(Error::NotFound(CHAIN, ADDR))));
	log.remove();

	// wrong ext 1
	let log = dir.create(Log { ext: "logs", ..Log::new() });
	let log_paths = LogPath::find_by_chain(&dir.dir, CHAIN).unwrap().collect();
	assert_eq!(sort_paths(log_paths), &paths);

	// wrong ext 2
	tornado2.remove();
	let log_paths = LogPath::find_by_chain(&dir.dir, CHAIN).unwrap().collect();
	assert_eq!(sort_paths(log_paths), &paths[..2]);
	log.remove();

	// TODO: wrong file type
	//create_dir_all(&paths[2]).unwrap();
	//let res = LogPath::find_by_chain(&dir.dir, CHAIN);
	//assert!(matches!(res, Err(Error::Corrupted(_))));
}

#[test]
fn test_log_path_find_by_chain_first_and_last()
{
	let dir = dir!();

	let log = dir.create(Log { part: Some("2020-01"), ..Log::new() });
	let log_path = LogPath::find_by_chain(&dir.dir, CHAIN).unwrap().next().unwrap();
	let parts = log_path.parts.unwrap();
	assert_eq!(log_path.path, log.path());
	assert_eq!(parts.first.0, *b"2020-01");
	assert_eq!(parts.last.0, *b"2020-01");

	dir.create(Log { part: Some("2020-02"), ..Log::new() });
	let log_path = LogPath::find_by_chain(&dir.dir, CHAIN).unwrap().next().unwrap();
	let parts = log_path.parts.unwrap();
	assert_eq!(parts.first.0, *b"2020-01");
	assert_eq!(parts.last.0, *b"2020-02");

	dir.create(Log { part: Some("2020-04"), ..Log::new() });
	let log_path = LogPath::find_by_chain(&dir.dir, CHAIN).unwrap().next().unwrap();
	let parts = log_path.parts.unwrap();
	assert_eq!(parts.first.0, *b"2020-01");
	assert_eq!(parts.last.0, *b"2020-04");

	dir.create(Log { part: Some("2020-03"), ..Log::new() });
	let log_path = LogPath::find_by_chain(&dir.dir, CHAIN).unwrap().next().unwrap();
	let parts = log_path.parts.unwrap();
	assert_eq!(parts.first.0, *b"2020-01");
	assert_eq!(parts.last.0, *b"2020-04");

	dir.create(Log { part: Some("2019-12"), ..Log::new() });
	let log_path = LogPath::find_by_chain(&dir.dir, CHAIN).unwrap().next().unwrap();
	let parts = log_path.parts.unwrap();
	assert_eq!(parts.first.0, *b"2019-12");
	assert_eq!(parts.last.0, *b"2020-04");

	// conflicting part
	dir.create(Log::new());
	let res = LogPath::find_by_chain(&dir.dir, CHAIN);
	assert!(matches!(res, Err(Error::NotFound(CHAIN, ADDR))));
}

#[test]
fn test_log_path_find_all_errors()
{
	let dir = dir!();
	let tornado1 = dir.create(Log {
		chain: "mainnet",
		addr: "0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2",
		..Log::new()
	});
	let tornado2 = dir.create(Log {
		chain: "bsc",
		addr: "0x82af49447d8a07e3bd95bd0d56f35241523fbab1",
		..Log::new()
	});
	let pool = dir.create(Log {
		chain: "arbitrum",
		typ: "uniswap3",
		addr: "0x15d34aaf54267db7d7c367839aaf71a00a2c6a65",
		..Log::new()
	});
	let paths = [tornado1.path(), tornado2.path(), pool.path()];

	// ok
	let log_paths = LogPath::find_all(&dir.dir).unwrap().collect();
	assert_eq!(sort_paths(log_paths), &paths);

	// wrong dir
	let res = LogPath::find_all(Path::new(WRONG_DIR));
	assert!(matches!(res, Err(Error::Io(_, _))));

	// invalid addr
	let log = dir.create(Log { addr: "0xff", ..Log::new() });
	let log_paths = LogPath::find_all(&dir.dir).unwrap().collect();
	assert_eq!(sort_paths(log_paths), &paths);
	log.remove();

	// conflicting chain
	let log = dir.create(Log { chain: "ethlive", ..Log::new() });
	let res = LogPath::find_all(&dir.dir);
	assert!(matches!(res, Err(Error::NotFound(CHAIN, ADDR))));
	log.remove();

	// conflicting typ
	let log = dir.create(Log { typ: "uniswap3", ..Log::new() });
	let res = LogPath::find_all(&dir.dir);
	assert!(matches!(res, Err(Error::NotFound(CHAIN, ADDR))));
	log.remove();

	// conflicting name
	let log = dir.create(Log { name: Some("name"), ..Log::new() });
	let res = LogPath::find_all(&dir.dir);
	assert!(matches!(res, Err(Error::NotFound(CHAIN, ADDR))));
	log.remove();

	// conflicting addr
	let addr = ADDR.to_string();
	let log = dir.create(Log { addr: &addr, ..Log::new() });
	let res = LogPath::find_all(&dir.dir);
	assert!(matches!(res, Err(Error::NotFound(CHAIN, ADDR))));
	log.remove();

	// conflicting part
	let log = dir.create(Log { part: Some("2020-01"), ..Log::new() });
	let res = LogPath::find_all(&dir.dir);
	assert!(matches!(res, Err(Error::NotFound(CHAIN, ADDR))));
	log.remove();

	// wrong ext 1
	let log = dir.create(Log { ext: "logs", ..Log::new() });
	let log_paths = LogPath::find_all(&dir.dir).unwrap().collect();
	assert_eq!(sort_paths(log_paths), &paths);

	// wrong ext 2
	tornado1.remove();
	let log_paths = LogPath::find_all(&dir.dir).unwrap().collect();
	assert_eq!(sort_paths(log_paths), &paths[1..]);
	log.remove();

	// TODO: wrong file type
	//create_dir_all(&paths[0]).unwrap();
	//let res = LogPath::find_all(&dir.dir);
	//assert!(matches!(res, Err(Error::Corrupted(_))));
}

#[test]
fn test_log_path_find_all_first_and_last()
{
	let dir = dir!();

	let log = dir.create(Log { part: Some("2020-01"), ..Log::new() });
	let log_path = LogPath::find_all(&dir.dir).unwrap().next().unwrap();
	let parts = log_path.parts.unwrap();
	assert_eq!(log_path.path, log.path());
	assert_eq!(parts.first.0, *b"2020-01");
	assert_eq!(parts.last.0, *b"2020-01");

	dir.create(Log { part: Some("2020-02"), ..Log::new() });
	let log_path = LogPath::find_all(&dir.dir).unwrap().next().unwrap();
	let parts = log_path.parts.unwrap();
	assert_eq!(parts.first.0, *b"2020-01");
	assert_eq!(parts.last.0, *b"2020-02");

	dir.create(Log { part: Some("2020-04"), ..Log::new() });
	let log_path = LogPath::find_all(&dir.dir).unwrap().next().unwrap();
	let parts = log_path.parts.unwrap();
	assert_eq!(parts.first.0, *b"2020-01");
	assert_eq!(parts.last.0, *b"2020-04");

	dir.create(Log { part: Some("2020-03"), ..Log::new() });
	let log_path = LogPath::find_all(&dir.dir).unwrap().next().unwrap();
	let parts = log_path.parts.unwrap();
	assert_eq!(parts.first.0, *b"2020-01");
	assert_eq!(parts.last.0, *b"2020-04");

	dir.create(Log { part: Some("2019-12"), ..Log::new() });
	let log_path = LogPath::find_all(&dir.dir).unwrap().next().unwrap();
	let parts = log_path.parts.unwrap();
	assert_eq!(parts.first.0, *b"2019-12");
	assert_eq!(parts.last.0, *b"2020-04");

	// conflicting part
	dir.create(Log::new());
	let res = LogPath::find_all(&dir.dir);
	assert!(matches!(res, Err(Error::NotFound(CHAIN, ADDR))));
}

#[test]
fn test_log_path_find()
{
	let dir = dir!();

	let log1 = dir.create(Log {
		chain: "mainnet",
		typ: "uniswap3",
		addr: "0x15d34aaf54267db7d7c367839aaf71a00a2c6a65",
		..Log::new()
	});
	let log2 = dir.create(Log {
		chain: "bsc",
		addr: "0x15d34aaf54267db7d7c367839aaf71a00a2c6a65",
		..Log::new()
	});
	let log3 = dir.create(Log {
		chain: "bsc",
		name: Some("1"),
		addr: "0x82af49447d8a07e3bd95bd0d56f35241523fbab1",
		part: Some("2020-01"),
		..Log::new()
	});
	let log4 = dir.create(Log {
		chain: "arbitrum",
		addr: "0x82af49447d8a07e3bd95bd0d56f35241523fbab1",
		..Log::new()
	});
	let log5 = dir.create(Log {
		chain: "arbitrum",
		name: Some("1"),
		addr: "0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2",
		..Log::new()
	});

	let log_paths = LogPath::find(&dir.dir, &[]).unwrap();
	assert_eq!(
		sort_paths(log_paths),
		[log1.path(), log2.path(), log3.path(), log4.path(), log5.path()],
	);

	let contracts = ["bsc".into(), "arbitrum:tornado-1".into()];
	let log_paths = LogPath::find(&dir.dir, &contracts).unwrap();
	assert_eq!(
		sort_paths(log_paths),
		[log2.path(), log3.path(), log5.path()],
	);

	let contracts = ["bsc".into(), "arbitrum:tornado-1".into(), "arbitrum".into()];
	let log_paths = LogPath::find(&dir.dir, &contracts).unwrap();
	assert_eq!(
		sort_paths(log_paths),
		[log2.path(), log3.path(), log4.path(), log5.path()],
	);
}

#[test]
fn test_log_path_seek()
{
	let path = Log { part: Some("2020-01"), ..Log::new() }.path().into();
	let mut log_path = LogPathBuilder::new(path).unwrap().unwrap().log_path;
	if let Some(parts) = log_path.parts.as_mut() {
		parts.first = Part(*b"2019-12");
		parts.last = Part(*b"2020-02");
	}

	assert_eq!(log_path.parts.as_ref().unwrap().current, b"2020-01");

	log_path.seek(Part(*b"2019-12"));
	assert_eq!(log_path.parts.as_ref().unwrap().current, b"2019-12");

	log_path.seek(Part(*b"2020-02"));
	assert_eq!(log_path.parts.as_ref().unwrap().current, b"2020-02");

	log_path.seek(Part(*b"2019-11"));
	assert_eq!(log_path.parts.as_ref().unwrap().current, b"2019-12");

	log_path.seek(Part(*b"2020-03"));
	assert_eq!(log_path.parts.as_ref().unwrap().current, b"2020-02");
}

#[test]
fn test_log_path_next()
{
	let path = Log { part: Some("2020-01"), ..Log::new() }.path().into();
	let mut log_path = LogPathBuilder::new(path).unwrap().unwrap().log_path;
	if let Some(parts) = log_path.parts.as_mut() {
		parts.first = Part(*b"2019-12");
		parts.last = Part(*b"2020-02");
	}

	log_path.seek(Part(*b"2019-12"));
	log_path.next();
	assert_eq!(log_path.parts.as_ref().unwrap().current, b"2020-01");
	assert_eq!(log_path.parts.as_ref().unwrap().first.0, *b"2019-12");
	assert_eq!(log_path.parts.as_ref().unwrap().last.0, *b"2020-02");

	log_path.seek(Part(*b"2020-02"));
	log_path.next();
	assert_eq!(log_path.parts.as_ref().unwrap().current, b"2020-03");
	assert_eq!(log_path.parts.as_ref().unwrap().first.0, *b"2019-12");
	assert_eq!(log_path.parts.as_ref().unwrap().last.0, *b"2020-03");
}

#[test]
#[should_panic(expected = "Part increment overflow")]
fn test_log_path_next_overflow()
{
	let path = Log { part: Some("2020-01"), ..Log::new() }.path().into();
	let mut log_path = LogPathBuilder::new(path).unwrap().unwrap().log_path;
	if let Some(parts) = log_path.parts.as_mut() {
		parts.last = Part::MAX;
	}

	log_path.seek(Part::MAX);
	log_path.next();
}
