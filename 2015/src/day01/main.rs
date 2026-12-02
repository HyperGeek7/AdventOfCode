use std::{fs, path::absolute};
use anyhow::{anyhow, Result};

fn part1(input_bytes: &[u8]) -> Result<i32> {
    let down_count: i32 = input_bytes.iter().filter(|&this_char| *this_char == b')').count().try_into()?;
    let up_count: i32 = input_bytes.iter().filter(|&this_char| *this_char == b'(').count().try_into()?;

    Ok(up_count - down_count)
}

fn part2(input_bytes: &[u8]) -> Result<usize> {
    let mut current_floor: i32 = 0;

    for (pos, char) in input_bytes.iter().enumerate() {
        if *char == b'(' {
            current_floor += 1;
        }
        else if *char == b')' {
            current_floor -= 1;
        }

        if current_floor < 0 {
            return Ok(pos + 1)
        }
    }

    Err(anyhow!("There is no basement"))
}

fn main() -> Result<()> {
    let input = fs::read_to_string(absolute("input_files/day01.txt")?)?;
    let input_bytes = input.as_bytes();
    println!("{}", part1(input_bytes)?);
    println!("{}", part2(input_bytes)?);

    Ok(())
}
