use std::collections::BTreeMap;
use std::path::Path;

use aoc2026::BoxError;

pub fn run(path: &Path) -> Result<(), BoxError> {
    let ids = aoc2026::parse_numeric_input(path)?;
    let counts = ids.iter().fold(BTreeMap::new(), |mut acc, &id| {
        *acc.entry(id).or_insert(0) += 1;
        acc
    });

    let mut sorted = counts.iter().collect::<Vec<_>>();
    sorted.sort_by_key(|(_id, count)| *count);

    let part1: i32 = sorted.iter().map(|(id, _)| *id).rev().take(3).product();
    println!("Part 1: {part1}");

    let part2: i32 = sorted.iter().map(|(id, _)| *id).take(3).product();
    println!("Part 2: {part2}");

    Ok(())
}
