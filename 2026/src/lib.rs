use std::fs;

pub type BoxError = Box<dyn std::error::Error>;

pub fn parse_numeric_input() -> Result<Vec<i32>, BoxError> {
    let path = std::env::args_os()
        .skip(1)
        .next()
        .ok_or_else(|| "missing input path".to_string())?;
    let input = fs::read_to_string(&path)?;
    let numbers = input
        .lines()
        .map(|line| line.parse::<i32>())
        .collect::<Result<Vec<_>, _>>()?;
    Ok(numbers)
}
