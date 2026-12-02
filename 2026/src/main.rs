mod day1;
mod day2;

use std::path::PathBuf;

use aoc2026::BoxError;

fn main() -> Result<(), BoxError> {
    let mut args = std::env::args_os().skip(1);
    let day = args
        .next()
        .and_then(|arg| arg.into_string().ok())
        .map(|s| s.parse::<u8>())
        .transpose()?
        .ok_or_else(|| "missing or invalid day number")?;
    let path = args
        .next()
        .map(PathBuf::from)
        .ok_or_else(|| "missing input path")?;

    match day {
        1 => day1::run(&path),
        2 => day2::run(&path),
        _ => return Err("invalid day number".into()),
    }
}
