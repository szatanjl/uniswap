use std::{
	fmt::{Display, Formatter, Result as FmtResult},
	time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy)]
pub struct Progress {
	pub start: Instant,
	pub first: u64,
	pub last: u64,
}

#[derive(Debug, Clone)]
pub struct ProgressInstant<'a> {
	pub parent: &'a Progress,
	pub perc: u8,
	pub elapsed: Duration,
	pub remaining: Duration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
struct DurationDisplay(Duration);

impl Progress
{

pub fn new(first: u64, last: u64) -> Self
{
	Self { start: Instant::now(), first, last }
}

pub fn progress(&self, cur: u64) -> ProgressInstant<'_>
{
	let perc = 1000 * (cur - self.first) / (self.last - self.first);
	let perc = u32::try_from(perc).map_or(1000, |perc| perc.clamp(1, 1000));
	let elapsed = self.start.elapsed();
	let remaining = elapsed * (1000 - perc) / perc;
	let perc = u8::try_from(perc / 10).unwrap_or(100);

	ProgressInstant { parent: self, perc, elapsed, remaining }
}

}

impl Display for ProgressInstant<'_>
{

fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult
{
	write!(f, "{:2}% of {} - {}; elapsed: {}, remaining: {}",
		self.perc, self.parent.first, self.parent.last,
		DurationDisplay(self.elapsed), DurationDisplay(self.remaining),
	)
}

}

impl Display for DurationDisplay
{

fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult
{
        let secs = self.0.as_secs();

        let days    = secs / (60 * 60 * 24);
        let hours   = secs / (60 * 60) % 24;
        let minutes = secs / 60 % 60;
        let secs    = secs % 60;

        if days > 0 {
                write!(f, "{}d {}h {}m {}s", days, hours, minutes, secs)
        } else if hours > 0 {
                write!(f, "{}h {}m {}s", hours, minutes, secs)
        } else if minutes > 0 {
                write!(f, "{}m {}s", minutes, secs)
        } else {
                write!(f, "{}s", secs)
        }
}

}
