use std::collections::HashMap;
use std::fs;
use std::path::absolute;
use std::time::Instant;

use anyhow::Result;

fn count_elements(input: &[&str]) -> Result<Vec<(i64, i64)>> {
    let mut accumulator: HashMap<i64, i64> = HashMap::new();
    for num in input {
        let num: i64 = num.parse()?;
        *accumulator.entry(num).or_default() += 1;
    }

    let key_sums: Vec<(i64, i64)> = accumulator.into_iter().collect();
    Ok(key_sums)
}

fn part1(input: &[&str]) -> Result<i64> {
    let mut key_sums = count_elements(input)?;
    key_sums.sort_by_key(|a| std::cmp::Reverse(a.1));

    key_sums.truncate(3);
    let result: i64 = key_sums.iter().map(|&x| x.0).product();

    Ok(result)
}

fn part2(input: &[&str]) -> Result<i64> {
    let mut key_sums = count_elements(input)?;
    key_sums.sort_by_key(|a| a.1);

    key_sums.truncate(3);
    let result: i64 = key_sums.iter().map(|&x| x.0).product();

    Ok(result)
}

fn main() -> Result<()> {
    let input = fs::read_to_string(absolute("input_files/day01.input.txt")?)?;
    let lines: Vec<&str> = input.split_terminator('\n').collect();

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
