use std::fs;
use std::path::absolute;
use std::time::Instant;

use anyhow::{Result, anyhow};
use itertools::Itertools;

fn chunk_compare(input: &str, i: usize) -> bool {
    let (candidate, _) = input.split_at(i);
    let mut candidate = candidate.to_string();
    for chunk in input.chars().chunks(i).into_iter().map(|x| x.collect_vec()) {
        if candidate.len() > chunk.len() {
            candidate.truncate(chunk.len());
        }

        let next_chars: Vec<Option<char>> = candidate
            .char_indices()
            .map(|(j, c)| {
                let compare_char = chunk[j];
                if compare_char == '?' {
                    Some(c)
                } else if c == '?' {
                    Some(compare_char)
                } else {
                    (c == compare_char).then_some(c)
                }
            })
            .collect();

        if next_chars.iter().any(|x| x.is_none()) {
            return false;
        }

        candidate = next_chars.iter().map(|x| x.unwrap()).collect();
    }

    true
}

fn part1(input: &[&str]) -> Result<usize> {
    input
        .iter()
        .map(|x| (1..=x.len()).find(|i| chunk_compare(x, *i)))
        .map(|x| x.ok_or_else(|| anyhow!("Found no answer!")))
        .sum()
}

fn part2(input: &[&str]) -> Result<usize> {
    let input = input.join("");
    (1..=input.len())
        .find(|i| chunk_compare(&input, *i))
        .ok_or_else(|| anyhow!("Found no answer!"))
}

fn main() -> Result<()> {
    let input = fs::read_to_string(absolute("input_files/day04.input.txt")?)?;
    let lines: Vec<&str> = input.lines().collect();

    let now = Instant::now();
    let part1_result = part1(&lines)?;
    let part1_time = now.elapsed().as_secs_f64();

    let now = Instant::now();
    let part2_result = part2(&lines)?;
    let part2_time = now.elapsed().as_secs_f64();

    println!(
        "Part 1 result: {}, took {} seconds",
        part1_result, part1_time
    );
    println!(
        "Part 2 result: {}, took {} seconds",
        part2_result, part2_time
    );

    Ok(())
}
