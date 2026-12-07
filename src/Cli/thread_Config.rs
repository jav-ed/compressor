#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

use std::{fmt, num::NonZeroUsize};

#[derive(Clone, Debug)]
pub enum thread_Mode {
    Auto,
    Manual(NonZeroUsize),
}

impl fmt::Display for thread_Mode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Auto => formatter.write_str("auto"),
            Self::Manual(count) => count.fmt(formatter),
        }
    }
}

pub fn parse_Thread_Mode(value: &str) -> Result<thread_Mode, String> {
    if value.eq_ignore_ascii_case("auto") {
        return Ok(thread_Mode::Auto);
    }

    value
        .parse::<NonZeroUsize>()
        .map(thread_Mode::Manual)
        .map_err(|_| format!("expected 'auto' or an integer in 1..={}", usize::MAX))
}

// Auto leaves one physical core free and caps the pool at the number of files.
// Always use at least one thread, including when there are no files.
pub fn resolve_Thread_Count(mode: &thread_Mode, file_Count: usize) -> usize {
    match mode {
        thread_Mode::Auto => num_cpus::get_physical()
            .saturating_sub(1)
            .clamp(1, file_Count.max(1)),
        thread_Mode::Manual(count) => count.get(),
    }
}
