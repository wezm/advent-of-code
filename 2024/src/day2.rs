use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub fn main(input: &Path) {
    part1(input);
    part2(input);
}

pub fn part1(input: &Path) {
    let file = BufReader::new(File::open(input).expect("unable to open input"));

    let mut safe_count = 0;
    let mut levels = Vec::new();
    for line in file.lines() {
        let line = line.expect("unable to read line");
        levels.clear();
        levels.extend(line.split_whitespace().map(|x| x.parse::<i32>().unwrap()));

        let signum = (levels[1] - levels[0]).signum();
        let safe = levels.windows(2).all(|window| match window {
            [a, b] => {
                let this_signum = (b - a).signum();
                let delta = (b - a).abs();
                this_signum == signum && delta > 0 && delta <= 3
            }
            _ => unreachable!(),
        });
        if safe {
            safe_count += 1
        }
    }

    println!("Part 1: {safe_count}");

}

pub fn part2(input: &Path) {
    let file = BufReader::new(File::open(input).expect("unable to open input"));

    let mut safe_count = 0;
    let mut levels = Vec::new();
    for line in file.lines() {
        let line = line.expect("unable to read line");
        levels.clear();
        levels.extend(line.split_whitespace().map(|x| x.parse::<i32>().unwrap()));

        let signum = (levels[1] - levels[0]).signum();
        let safe = levels.windows(2).filter(|window| match window {
            [a, b] => {
                let this_signum = (b - a).signum();
                let delta = (b - a).abs();
                this_signum == signum && delta > 0 && delta <= 3
            }
            _ => unreachable!(),
        }).count();

        dbg!(safe, levels.len().checked_sub(1).expect("levels is not long enough"));
        if safe >= levels.len().checked_sub(1).expect("levels is not long enough") {
            safe_count += 1
        }
    }

    println!("Part 2: {safe_count}");

}
