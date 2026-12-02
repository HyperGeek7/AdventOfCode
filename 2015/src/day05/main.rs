use anyhow::Result;
use std::{fs, path::absolute};
use fancy_regex::Regex;

fn part1(lines: &Vec<&str>) -> Result<usize> {
    let nice_count = lines
        .iter()
        .filter(|&&line| {
            !line.contains("ab")
                && !line.contains("cd")
                && !line.contains("pq")
                && !line.contains("xy")
                && line.chars().filter(|&ch| "aeiou".contains(ch)).count() >= 3
                && line
                    .char_indices()
                    .any(|(i, ch)| line.chars().nth(i + 1).unwrap_or('\0') == ch)
        })
        .count();

    Ok(nice_count)
}

fn part2(lines: &Vec<&str>) -> Result<usize> {
    let regex = Regex::new(r"(..).*\1")?;
    let nice_count = lines
        .iter()
        .filter(|&&line| {
            line.char_indices().any(|(i, ch)| line.chars().nth(i+2).unwrap_or('\0') == ch)
            && regex.is_match(line).unwrap_or(false)
        })
        .count();

    Ok(nice_count)
}

fn main() -> Result<()> {
    let input = fs::read_to_string(absolute("input_files/day05.txt")?)?;
    let lines = input.split_terminator('\n').collect();

    println!("{}", part1(&lines)?);
    println!("{}", part2(&lines)?);

    Ok(())
}
