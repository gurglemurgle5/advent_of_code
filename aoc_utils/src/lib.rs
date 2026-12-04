pub mod grid;
pub mod input_manager;
pub mod intcode;
pub mod prelude;

use std::{fmt::Display, ops::RangeInclusive};

#[must_use]
pub fn gcd(a: i32, b: i32) -> i32 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

#[must_use]
pub fn gcd_i64(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd_i64(b, a % b) }
}

#[must_use]
pub fn lcm(a: i32, b: i32) -> i32 {
    if a == 0 && b == 0 {
        return 0;
    }
    let gcd = gcd(a, b);
    a.abs() * (b.abs() / gcd)
}

#[must_use]
pub fn lcm_i64(a: i64, b: i64) -> i64 {
    if a == 0 && b == 0 {
        return 0;
    }
    let gcd = gcd_i64(a, b);
    a.abs() * (b.abs() / gcd)
}

pub fn range_reduce<T: Clone + Copy + Ord>(ranges: &[RangeInclusive<T>]) -> Vec<RangeInclusive<T>> {
    let mut ranges = ranges.to_vec();
    ranges.sort_by_key(|range| *range.start());

    for left in 0..(ranges.len() - 1) {
        for right in (left + 1)..(ranges.len()) {
            while right < ranges.len() && ranges[left].contains(ranges[right].start()) {
                ranges[left] =
                    *ranges[left].start()..=*(ranges[left].end().max(ranges[right].end()));
                ranges.remove(right);
            }
        }
    }

    ranges
}

pub trait Year {
    fn day(day: u8) -> Option<DayHandle>;
}

#[allow(unused_variables)]
pub trait Day
where
    Self: 'static,
{
    fn part1(input: &str) -> impl Into<DayOutput>;

    fn part2(input: &str) -> impl Into<DayOutput>;
}

#[derive(Debug, PartialEq, Eq)]
pub enum DayOutput {
    Signed(i64),
    Unsigned(u64),
    USize(usize),
    String(String),
}

impl Display for DayOutput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Signed(val) => val.fmt(f),
            Self::Unsigned(val) => val.fmt(f),
            Self::USize(val) => val.fmt(f),
            Self::String(val) => val.fmt(f),
        }
    }
}

impl From<i32> for DayOutput {
    fn from(value: i32) -> Self {
        DayOutput::Signed(value.into())
    }
}

impl From<u32> for DayOutput {
    fn from(value: u32) -> Self {
        DayOutput::Unsigned(value.into())
    }
}

impl From<i64> for DayOutput {
    fn from(value: i64) -> Self {
        DayOutput::Signed(value)
    }
}

impl From<u64> for DayOutput {
    fn from(value: u64) -> Self {
        DayOutput::Unsigned(value)
    }
}

impl From<usize> for DayOutput {
    fn from(value: usize) -> Self {
        DayOutput::USize(value)
    }
}

impl From<String> for DayOutput {
    fn from(value: String) -> Self {
        DayOutput::String(value)
    }
}

impl From<!> for DayOutput {
    fn from(value: !) -> Self {
        value
    }
}

// we have dyn at home
pub struct DayHandle {
    part1_fn: &'static dyn Fn(&str) -> DayOutput,
    part2_fn: &'static dyn Fn(&str) -> DayOutput,
}

impl DayHandle {
    pub const fn new<T: Day>() -> DayHandle {
        let part1_fn = &|input: &str| T::part1(input).into();
        let part2_fn = &|input: &str| T::part2(input).into();
        DayHandle { part1_fn, part2_fn }
    }

    pub fn part1(&self, input: &str) -> DayOutput {
        (self.part1_fn)(input)
    }

    pub fn part2(&self, input: &str) -> DayOutput {
        (self.part2_fn)(input)
    }
}
