use std::path::absolute;
use std::time::Instant;
use std::{collections::HashSet, fs};

use anyhow::Result;
use itertools::Itertools;

fn locate_trees(input: &[&str]) -> HashSet<(usize, usize)> {
    input
        .iter()
        .enumerate()
        .flat_map(|(y, line)| {
            line.char_indices()
                .filter_map(move |(x, c)| if c == '#' { Some((x, y)) } else { None })
        })
        .collect()
}

fn part1(input: &[&str]) -> usize {
    let tree_coords = locate_trees(input);

    // Awww yeah!
    // Functional.
    // Programming.
    // Hellscape.

    // Let's break this nonsense down:
    tree_coords
        .iter()
        // We want consider all possible pairs of coordinates
        .combinations(2)
        // combinations(2) is guaranteed to return Vecs of length 2,
        // but for the sake of readability, let's grab them and make tuples.
        .map(|x| (x[0], x[1]))
        .filter_map(|((x1, y1), (x2, y2))| {
            // A square means the difference of the sides must be equal.
            if x1.abs_diff(*x2) == y1.abs_diff(*y2)
                // And it only counts if the other two corners both exist.
                && tree_coords.contains(&(*x1, *y2))
                && tree_coords.contains(&(*x2, *y1))
            {
                // To eliminate duplicates, we need to sort our set of corners.
                let mut coord_set = [(x1, y1), (x1, y2), (x2, y1), (x2, y2)];
                coord_set.sort();
                Some(coord_set)
            } else {
                None
            }
        })
        // Let itertools filter out our dupes...
        .unique()
        // And return how many we have left over.
        .count()
}

fn part2(input: &[&str]) -> usize {
    let tree_coords = locate_trees(input);

    // Most of this logic is exactly the same as part 1, so I've stripped out the comments.

    tree_coords
        .iter()
        .sorted()
        .combinations(2)
        .map(|x| (x[0], x[1]))
        // To make some subtraction less painful later, we want to guarantee that
        // "point 2" is neither above nor to the left of "point 1".
        .filter(|((x1, y1), (x2, y2))| *x1 <= *x2 && *y1 <= *y2)
        .filter_map(|((x1, y1), (x2, y2))| {
            // Alright, fiesta time.

            // Go ahead and copy these to owned variables.
            // This probably wastes some time and memory,
            // but they're usizes - I *think* my machine can handle it.
            let x1 = x1.to_owned();
            let y1 = y1.to_owned();
            let x2 = x2.to_owned();
            let y2 = y2.to_owned();

            // The filter we did earlier means these subtractions are always safe.
            let x_diff = x2 - x1;
            let y_diff = y2 - y1;
            // And this is an addition, so it's always safe as well.
            let y3 = y2 + x_diff;

            // What I'm doing here is taking the first two points as ends of a line segment,
            // and then "winding" out the square that would be formed from another
            // couple of sides of the same length:
            // point 3 is (x2 - y_diff, y2 + x_diff)
            // point 4 is (x3 - x_diff, y3 - y_diff)
            // My geometry has long since left me.
            // There's probably a smarter or more efficient way to grab those other two points,
            // but this is what I derived from staring at the examples. It gets the right answer,
            // and it's easy enough to understand if you're looking at the demo inputs.
            // Good enough for me.

            // These are all usizes, which means they panic if an operation takes them negative.
            // Since negative coordinates can never be on our grid anyways, may as well use
            // checked_sub() and if let to only operate on coordinates that can possibly exist.
            if let Some(x3) = x2.checked_sub(y_diff)
                && let Some(x4) = x3.checked_sub(x_diff)
                && let Some(y4) = y3.checked_sub(y_diff)
                // Points 1 and 2 are guaranteed to be in tree_coords,
                // so we only need to check for the two new points we derived.
                && tree_coords.contains(&(x3, y3))
                && tree_coords.contains(&(x4, y4))
            {
                // And from here, the rest is pretty much the same as part 1.
                let mut coord_set = [(x1, y1), (x2, y2), (x3, y3), (x4, y4)];
                coord_set.sort();
                Some(coord_set)
            } else {
                None
            }
        })
        .unique()
        .count()
}

fn main() -> Result<()> {
    let input = fs::read_to_string(absolute("input_files/day03.input.txt")?)?;
    let lines: Vec<&str> = input.lines().collect();

    let now = Instant::now();
    let part1_result = part1(&lines);
    let part1_time = now.elapsed().as_secs_f64();

    let now = Instant::now();
    let part2_result = part2(&lines);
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
