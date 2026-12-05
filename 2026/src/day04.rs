use std::fs;
use std::path::absolute;
use std::time::Instant;

use anyhow::{Context, Result};

fn chunk_compare(input: &[u8], i: usize) -> bool {
    let mut candidate = input[..i].to_vec();
    for chunk in input.chunks(i) {
        if candidate.len() > chunk.len() {
            candidate = candidate[..chunk.len()].to_vec();
        }

        let next_chars: Vec<Option<u8>> = candidate
            .iter()
            .enumerate()
            .map(|(char_pos, &c)| {
                let compare_char = chunk[char_pos];
                if compare_char == b'?' {
                    Some(c)
                } else if c == b'?' {
                    Some(compare_char)
                } else {
                    (c == compare_char).then_some(c)
                }
            })
            .collect();

        if next_chars.iter().any(Option::is_none) {
            return false;
        }

        candidate = next_chars.iter().map(|x| x.unwrap()).collect();
    }

    true
}

fn part1(input: &[&str]) -> Result<usize> {
    input
        .iter()
        .enumerate()
        .map(|(line_no, line)| {
            (
                line_no,
                (1..=line.len()).find(|i| chunk_compare(line.as_bytes(), *i)),
            )
        })
        .map(|(line_no, answer)| {
            answer.with_context(|| format!("Found no answer on line {line_no}"))
        })
        .sum()
}

fn part2(input: &[&str]) -> Result<usize> {
    let input = input.join("");
    (1..=input.len())
        .find(|i| chunk_compare(input.as_bytes(), *i))
        .with_context(|| "Found no answer!")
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

    println!("Part 1 result: {part1_result}, took {part1_time} seconds");
    println!("Part 2 result: {part2_result}, took {part2_time} seconds");

    Ok(())
}
