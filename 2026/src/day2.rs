use std::{fs, path::Path};

use aoc2026::BoxError;

const PATTERN: &[u8] = b"roygbv";

pub fn run(path: &Path) -> Result<(), BoxError> {
    let program = fs::read(path)?;

    let distance = part1(program.trim_ascii())?;
    println!("Part 1: {distance}");

    Ok(())
}

fn part1(program: &[u8]) -> Result<usize, BoxError> {
    // skip 1 because that's where we start and don't want to find it.
    let mut waypoints = PATTERN.iter().copied().cycle().skip(1);

    let mut distance = 0;
    for &c in program {
        // guard against infinite loop
        if !PATTERN.contains(&c) {
            return Err(format!("unexpected character in program: '{c}'").into());
        }
        let Some(count) = waypoints.position(|waypoint| waypoint == c) else {
            return Err(format!("unexpected character in program: '{c}'").into());
        };
        distance += count + 1;
    }

    Ok(distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1(b"obbvb").unwrap(), 16);
        assert_eq!(part1(b"roygbv").unwrap(), 11);
        assert_eq!(part1(b"vbgyor").unwrap(), 30);
        assert_eq!(part1(b"vvvvvv").unwrap(), 35);
    }
}
