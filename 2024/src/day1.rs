use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub fn main(input: &Path) {
    let file = BufReader::new(File::open(input).expect("unable to open input"));

    let mut group1 = Vec::new();
    let mut group2 = Vec::new();

    for line in file.lines() {
        let line = line.expect("error reading input line");
        let mut split = line.split_ascii_whitespace();
        let mut next = || split.next().unwrap().parse::<i32>().unwrap();
        group1.push(next());
        group2.push(next());
    }

    group1.sort();
    group2.sort();

    let part1: i32 = group1
        .iter()
        .copied()
        .zip(group2.iter().copied())
        .map(|(a, b)| (a - b).abs())
        .sum();

    println!("Part 1: {part1}");

    let counts = group2.into_iter().fold(HashMap::new(), |mut counts, n| {
        *counts.entry(n).or_insert(0) += 1;
        counts
    });

    let part2: i32 = group1
        .iter()
        .copied()
        .map(|n| counts.get(&n).copied().unwrap_or(0) * n)
        .sum();
    println!("Part 2: {part2}");
}
