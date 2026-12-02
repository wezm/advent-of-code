use std::{fs, path::Path};

pub type BoxError = Box<dyn std::error::Error>;

pub fn parse_numeric_input(path: &Path) -> Result<Vec<i32>, BoxError> {
    let input = fs::read_to_string(&path)?;
    let numbers = input
        .lines()
        .map(|line| line.parse::<i32>())
        .collect::<Result<Vec<_>, _>>()?;
    Ok(numbers)
}
