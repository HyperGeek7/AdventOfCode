use std::fs;
use std::iter;
use std::path::absolute;
use std::time::Instant;

use anyhow::{Result, anyhow};
use itertools::Itertools;

#[derive(Debug)]
enum StringChunk {
    Static(String),
    Variable(usize),
}

impl StringChunk {
    fn possible_values(&self, possible_chars: &[char]) -> Vec<String> {
        match self {
            StringChunk::Static(my_str) => vec![my_str.to_owned()],
            StringChunk::Variable(char_count) => iter::repeat_n(possible_chars.iter(), *char_count)
                .multi_cartesian_product()
                .map(String::from_iter)
                .collect(),
        }
    }
}

fn evaluate_match(matched_str: &str) -> usize {
    let target_length = matched_str.len();

    for i in 1..target_length {
        let (prefix, _) = matched_str.split_at(i);
        let multiple = target_length.div_ceil(i);
        let mut test_string = prefix.repeat(multiple);
        test_string.truncate(target_length);

        if test_string == matched_str {
            return i;
        }
    }

    target_length
}

fn brute_force_match(input: &str) -> Result<usize> {
    let possible_chars: Vec<char> = input.chars().filter(|&c| c != '?').unique().collect();

    if possible_chars.len() <= 1 {
        return Ok(1);
    }

    let mut string_chunks: Vec<StringChunk> = Vec::new();
    let mut this_chunk: Option<Vec<char>> = None;
    let mut variable_size: Option<usize> = None;

    for c in input.chars() {
        if c == '?' {
            if let Some(ref done_chunk) = this_chunk {
                string_chunks.push(StringChunk::Static(done_chunk.iter().collect()));
                this_chunk = None;
            }
            if let Some(variable_length) = variable_size {
                variable_size = Some(variable_length + 1);
            } else {
                variable_size = Some(1);
            }
        } else {
            if let Some(variable_length) = variable_size {
                string_chunks.push(StringChunk::Variable(variable_length));
                variable_size = None;
            }
            if let Some(ref mut cur_chunk) = this_chunk {
                cur_chunk.push(c);
            } else {
                this_chunk = Some(vec![c]);
            }
        }
    }

    if let Some(ref done_chunk) = this_chunk {
        string_chunks.push(StringChunk::Static(done_chunk.iter().collect()));
    }
    if let Some(variable_length) = variable_size {
        string_chunks.push(StringChunk::Variable(variable_length));
    }

    string_chunks
        .iter()
        .map(|x| x.possible_values(&possible_chars))
        .multi_cartesian_product()
        .map(|x| x.join(""))
        .map(|x| evaluate_match(&x))
        .min()
        .ok_or_else(|| anyhow!("Couldn't find a minimum length?!"))
}

fn part1(input: &[&str]) -> Result<usize> {
    Ok(input.iter().map(|x| brute_force_match(x).unwrap()).sum())
}

fn part2(input: &[&str]) -> Result<usize> {
    let input = input.join("");
    brute_force_match(&input)
}

fn main() -> Result<()> {
    let input = fs::read_to_string(absolute("input_files/day04.input.txt")?)?;
    let lines: Vec<&str> = input.lines().collect();

    let now = Instant::now();
    let part1_result = part1(&lines)?;
    let part1_time = now.elapsed().as_secs_f64();

    let now = Instant::now();
    //let part2_result = part2(&lines)?;
    let part2_result = 0;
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
