use std::fs;
use std::path::absolute;
use std::time::Instant;
use std::{
    cmp::{Ordering, Reverse},
    collections::HashMap,
};

use anyhow::{Result, anyhow};

fn part1(input: &str) -> Result<usize> {
    let color_positions: HashMap<char, usize> =
        "roygbv".char_indices().map(|(i, c)| (c, i)).collect();

    let mut distance_traveled = 0;
    let mut current_pos = 0;

    for next_color in input.chars() {
        let next_pos = *color_positions
            .get(&next_color)
            .ok_or_else(|| anyhow!("{} isn't a color!", next_color))?;

        let this_move = match current_pos.cmp(&next_pos) {
            Ordering::Less => next_pos - current_pos,
            Ordering::Equal => color_positions.len(),
            Ordering::Greater => color_positions.len() - (current_pos - next_pos),
        };

        distance_traveled += this_move;
        current_pos = next_pos;
    }

    Ok(distance_traveled)
}

fn part2(input: &str) -> Result<usize> {
    let color_sort: HashMap<char, usize> = "oygbvr".char_indices().map(|(i, c)| (c, i)).collect();

    let mut input_chars: Vec<char> = input.chars().collect();
    input_chars.sort_by_key(|x| Reverse(color_sort.get(x)));
    let final_string: String = input_chars.into_iter().collect();
    let result = part1(&final_string)?;

    Ok(result)
}

fn main() -> Result<()> {
    let input = fs::read_to_string(absolute("input_files/day02.input.txt")?)?;
    let line: &str = input.lines().next().expect("Input, anyone?");

    let now = Instant::now();
    let part1_result = part1(line)?;
    let part1_time = now.elapsed().as_secs_f64();

    let now = Instant::now();
    let part2_result = part2(line)?;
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
