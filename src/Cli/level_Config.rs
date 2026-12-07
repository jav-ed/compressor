#![allow(non_snake_case)]

use std::{fmt::Display, ops::RangeInclusive, str::FromStr};

pub fn parse_Brotli_Level(value: &str) -> Result<u32, String> {
    parse_Level(value, 0..=11)
}

pub fn parse_Gzip_Level(value: &str) -> Result<u32, String> {
    parse_Level(value, 1..=12)
}

pub fn parse_Zstd_Level(value: &str) -> Result<i32, String> {
    parse_Level(value, 1..=22)
}

// Keep the allowed range in the error even when the value overflows the codec's type.
fn parse_Level<T: FromStr + Ord + Display>(
    value: &str,
    range: RangeInclusive<T>,
) -> Result<T, String> {
    match value.parse::<T>() {
        Ok(level) if range.contains(&level) => Ok(level),
        _ => Err(format!(
            "expected an integer in {}..={}",
            range.start(),
            range.end()
        )),
    }
}
