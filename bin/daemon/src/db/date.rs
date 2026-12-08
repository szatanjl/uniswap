use std::{
	fmt::{Display, Formatter, Result as FmtResult},
	fs::{read, write},
	path::PathBuf,
	result::Result as StdResult,
	str::Utf8Error,
	time::Duration,
};

use chrono::{DateTime, Datelike as _, ParseError, Utc};
use thiserror::Error;

use crate::log::error;

#[derive(Debug, Error)]
pub enum Error {
	#[error("Invalid UTF-8: {0}")]
	Utf8(#[from] Utf8Error),
	#[error("Parse date error: {0}")]
	Parse(#[from] ParseError),
}

pub type Result<T = (), E = Error> = StdResult<T, E>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date(DateTime<Utc>);

#[expect(clippy::struct_field_names, reason = "False positive")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day {
	year: i32,
	month: u32,
	day: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Month {
	year: i32,
	month: u32,
}

#[derive(Debug)]
pub struct DateFile {
	fname: PathBuf,
	date: Date,
}

impl TryFrom<&[u8]> for Date
{

type Error = Error;

fn try_from(bytes: &[u8]) -> Result<Self, Self::Error>
{
	let s = str::from_utf8(bytes)?;
	let date = DateTime::parse_from_rfc3339(s)?;

	Ok(Self(date.with_timezone(&Utc)))
}

}

impl Display for Date
{

fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult
{
	write!(f, "{}", self.0.to_rfc3339())
}

}

impl Date
{

pub fn now() -> Self
{
	Self(Utc::now())
}

pub fn day(&self) -> Day
{
	Day {
		year: self.0.year(),
		month: self.0.month(),
		day: self.0.day(),
	}
}

pub fn month(&self) -> Month
{
	Month {
		year: self.0.year(),
		month: self.0.month(),
	}
}

pub fn add(self, duration: Duration) -> Self
{
	Self(self.0 + duration)
}

}

impl Display for Day
{

fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult
{
	write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
}

}

impl Display for Month
{

fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult
{
	write!(f, "{:04}-{:02}", self.year, self.month)
}

}

impl Month
{

pub fn next(self) -> Self
{
	assert!(self.year <= 9999_i32 && self.month <= 12, "Month increment overflow");

	if self.month >= 12 {
		Self { year: self.year + 1, month: 1 }
	} else {
		Self { year: self.year, month: self.month + 1 }
	}
}

}

impl DateFile
{

pub const fn null() -> Self
{
	Self { fname: PathBuf::new(), date: Date(DateTime::<Utc>::MIN_UTC) }
}

pub fn new(fname: PathBuf) -> Result<Self>
{
	let date = match read(&fname) {
		Ok(date) => Date::try_from(date.as_slice())?,
		Err(_) => Date(DateTime::<Utc>::MIN_UTC),
	};

	Ok(Self { fname, date })
}

pub const fn get(&self) -> Date
{
	self.date
}

pub fn set(&mut self)
{
	self.date = Date::now();
	if !self.fname.as_os_str().is_empty() &&
	   let Err(e) = write(&self.fname, self.date.to_string()) {
		error!("Filesystem error: {}: {}", self.fname.display(), e);
	}
}

}

#[cfg(test)]
mod tests
{

use super::{Day, Month};

#[test]
fn test_day_ord()
{
	assert!(Day { year: 2020, month: 1, day: 1 } < Day { year: 2020, month: 1, day: 2 });
	assert!(Day { year: 2020, month: 1, day: 2 } < Day { year: 2020, month: 2, day: 1 });
	assert!(Day { year: 2020, month: 2, day: 2 } < Day { year: 2021, month: 1, day: 1 });
}

#[test]
fn test_month_ord()
{
	assert!(Month { year: 2020, month: 1 } < Month { year: 2020, month: 2 });
	assert!(Month { year: 2020, month: 2 } < Month { year: 2021, month: 1 });
}

}
