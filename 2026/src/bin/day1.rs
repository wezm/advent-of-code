use std::{collections::BTreeMap, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .skip(1)
        .next()
        .expect("missing input path");
    let input = fs::read_to_string(&path)?;
    let ids = input
        .lines()
        .map(|line| line.parse::<i32>())
        .collect::<Result<Vec<_>, _>>()?;

    let counts = ids.iter().fold(BTreeMap::new(), |mut acc, &id| {
        *acc.entry(id).or_insert(0) += 1;
        acc
    });

    let mut sorted = counts.iter().collect::<Vec<_>>();
    sorted.sort_by_key(|(id, count)| *count);

    let part1: i32 = sorted.iter().map(|(id, _)| *id).rev().take(3).product();
    println!("Part 1: {part1}");

    let part2: i32 = sorted.iter().map(|(id, _)| *id).take(3).product();
    println!("Part 2: {part2}");

    Ok(())
}
