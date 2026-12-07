use std::collections::HashMap;
use std::collections::HashSet;
use std::fs;

use anyhow::bail;
use anyhow::{Context, Result};
use itertools::Itertools;

mod util;
use crate::util::time_function;

fn build_grid(input: &[&str]) -> Result<HashMap<usize, HashSet<usize>>> {
    let mut nodes: HashMap<usize, HashSet<usize>> = HashMap::new();

    for line in input {
        let (node_no, remainder) = line
            .split_once('-')
            .with_context(|| format!("Line {line} had no dash"))?;
        let node_no: usize = node_no.parse()?;
        let connected_nodes: Vec<usize> = remainder
            .split(',')
            .map(str::parse)
            .collect::<Result<Vec<usize>, _>>()?;

        nodes.entry(node_no).or_default().extend(&connected_nodes);

        for target_node in connected_nodes {
            nodes.entry(target_node).or_default().insert(node_no);
        }
    }

    Ok(nodes)
}

fn part1(mut nodes: HashMap<usize, HashSet<usize>>) -> Result<usize> {
    loop {
        let extracted_nodes: Vec<(usize, HashSet<usize>)> =
            nodes.extract_if(|_, v| v.len() < 4).collect();

        for (node_to_remove, related_nodes) in extracted_nodes {
            for related_node in related_nodes {
                if let Some(x) = nodes.get_mut(&related_node) {
                    x.remove(&node_to_remove);
                }
            }
        }

        if nodes.len() <= 1 {
            return nodes.keys().next().context("Ran out of elements.").copied();
        }
    }
}

const RIGHT: [i8; 2] = [1, 0];
const DOWN: [i8; 2] = [0, 1];
const LEFT: [i8; 2] = [-1, 0];
const UP: [i8; 2] = [0, -1];
const MOVE_ORDER: [[i8; 2]; 4] = [RIGHT, DOWN, LEFT, UP];

fn add_coords(coord: [usize; 2], direction: &[i8; 2]) -> Result<[usize; 2]> {
    coord
        .into_iter()
        .zip(direction)
        .map(|(a, b)| (a as i8 + *b) as usize)
        .collect_array::<2>()
        .with_context(|| format!("Couldn't add {direction:?} to {coord:?}."))
}

fn get_node<'a>(
    nodes: &'a HashMap<usize, HashSet<usize>>,
    i: &usize,
) -> Result<&'a HashSet<usize>> {
    nodes
        .get(i)
        .with_context(|| format!("Couldn't find node {i}"))
}

fn part2(nodes: HashMap<usize, HashSet<usize>>) -> Result<String> {
    let mut node_coords: HashMap<usize, [usize; 2]> = HashMap::new();
    let mut reducing_nodes = nodes.clone();

    let mut this_node = *nodes
        .iter()
        .filter_map(|(node, connected_nodes)| (connected_nodes.len() == 2).then_some(node))
        .next()
        .context("This grid has no corners!")?;
    let mut y = 0_usize;
    let mut x = 0_usize;

    println!("Begin at {this_node}");

    let mut moves_in_order = MOVE_ORDER.iter().cycle();
    // I know unwrap is naughty, but if the cycle iterator has run out of elements,
    // I have *so many questions*.
    let mut moving_dir = moves_in_order.next().unwrap();
    while reducing_nodes.len() > 0 {
        let outer_ring: HashMap<usize, HashSet<usize>> = reducing_nodes
            .iter()
            .filter(|(_, v)| v.iter().filter(|&x| reducing_nodes.contains_key(x)).count() < 4)
            .map(|(k, v)| (*k, v.clone()))
            .collect();

        loop {
            node_coords.insert(this_node, [x, y]);
            // Find all of the current node's neighbors that haven't been assigned yet.
            let viable_neighbors: Vec<usize> = outer_ring
                .get(&this_node)
                .with_context(|| {
                    format!("Node {this_node} was not in the outer ring during processing!")
                })?
                .iter()
                .filter(|&x| !node_coords.contains_key(x) && outer_ring.contains_key(x))
                .copied()
                .collect();
            let mut ring_out = false;

            match viable_neighbors.len() {
                0 => {
                    // We have run out of ring.
                    // We'll need to reset ourselves to the next one, but that'll wait a little bit.

                    ring_out = true;
                }
                2 => {
                    // This means we're at our starting corner in the top left.
                    // We have to decide which node is clockwise from us.

                    if x == 0 && y == 0 {
                        // If we're on the outermost ring, we just pick one, doesn't matter which.
                        this_node = viable_neighbors[0];
                    } else {
                        // Otherwise, there's some shenanigans we have to get up to.
                        let (outer_node, _) = node_coords.iter().find(|(_, [node_x, node_y])| *node_y == y - 1 && *node_x == x + 1).with_context(|| format!("Tried to find node up-right from {this_node}, but it didn't exist."))?;
                        this_node = viable_neighbors
                            .iter()
                            .filter(|&a| {
                                if let Some(neighbor_nodes) = nodes.get(a) {
                                    neighbor_nodes.contains(outer_node)
                                        && neighbor_nodes.contains(&this_node)
                                } else {
                                    false
                                }
                            })
                            .copied()
                            .next()
                            .with_context(|| format!("Node {this_node} had no clockwise node"))?;
                    }
                }
                1 => {
                    // If there's only one neighbor, we don't exactly have a lot of options.
                    this_node = viable_neighbors[0];
                }
                _ => {
                    bail!("Got an impossible state while running the ring!")
                }
            }

            [x, y] = add_coords([x, y], moving_dir)?;

            if ring_out {
                // Finish the loop so we're at top-left.
                if let Some((next_node, _)) = node_coords.iter().find(|(_, v)| **v == [x, y]) {
                    this_node = *next_node;
                }
            }

            if get_node(&nodes, &this_node)?
                .iter()
                .filter(|&a| reducing_nodes.contains_key(a))
                .count()
                == 2
            {
                // If we're on a corner of the outer ring, we rotate our movement direction.
                moving_dir = moves_in_order.next().unwrap();
            }

            if ring_out {
                // When a ring is completed, we do a few things to reset ourselves to the next one:

                // Discard the current outer ring so a new one can be made.
                for node in outer_ring.keys() {
                    reducing_nodes.remove(node);
                }
                
                // Check to see if we're done done.
                if outer_ring.len() > 1 {
                    // Find our next top-left corner.
                    // This is diagonally down-right from our current position, which means it's the only
                    // shared neighbor between our two neighbors on the current ring that isn't us.

                    let ring_neighbors: Vec<&HashSet<usize>> = get_node(&nodes, &this_node)?
                        .iter()
                        .filter_map(|a| if outer_ring.contains_key(a) {
                            nodes.get(a)
                        } else {
                            None
                        })
                        .collect();
                    this_node = *ring_neighbors[0].intersection(ring_neighbors[1]).find(|a| **a != this_node).context("No available top-left.")?;

                    // Increment x and y to nudge us in a ring.
                    x += 1;
                    y += 1;
                }

                break;
            }
        }
    }
    
    let max_x = node_coords.iter().map(|(_, [x, _])| *x).max().context("You *ran out of X's?! HOW?!")?;
    let max_y = node_coords.iter().map(|(_, [_, y])| *y).max().context("You *ran out of Y's?! HOW?!")?;

    println!("Bottom right corner at {max_x}, {max_y}");
    let center = (max_x / 2, max_y / 2);
    if let Some((center_node, _)) = node_coords.iter().find(|(_, [x, y])| (*x, *y) == center) {
        println!("Center node is {center_node}");
    }

    let [mut node1_x, mut node1_y] = node_coords.get(&1).copied().context("Node 1 where?!")?;
    let [mut node2_x, mut node2_y] = node_coords.get(&2).copied().context("Node 2 where?!")?;
    let [mut node3_x, mut node3_y] = node_coords.get(&3).copied().context("Node 3 where?!")?;

    //if node1_y != node3_y { // Demo code
    // If node 1's x isn't between 2 and 3's x's, we need to rotate.
    if !((node3_x < node1_x && node1_x < node2_x) || (node3_x > node1_x && node1_x > node2_x)) {
        println!("Rotating...");
        // Rotate the thing!
        node_coords = node_coords.iter().map(|(node, [x, y])| 
                // This isn't a proper rotation, but we're going to flip
                // horizontally and/or vertically later, so it doesn't matter.
                (*node, [*y, *x])
        ).collect();

        [node1_x, node1_y] = node_coords.get(&1).copied().context("Node 1 where?!")?;
        [node2_x, node2_y] = node_coords.get(&2).copied().context("Node 2 where?!")?;
        [node3_x, node3_y] = node_coords.get(&3).copied().context("Node 3 where?!")?;
    }

    if node1_x < node2_x {
        println!("Flipping horizontally...");
        // Flip horizontally
        node_coords = node_coords.iter().map(|(node, [x, y])| 
                // Rotate clockwise:
                // x -> max_y - x
                // y -> max_x - y
                (*node, [max_x - x, *y])
        ).collect();

        [_, node1_y] = node_coords.get(&1).copied().context("Node 1 where?!")?;
        [node2_x, node2_y] = node_coords.get(&2).copied().context("Node 2 where?!")?;
        [node3_x, node3_y] = node_coords.get(&3).copied().context("Node 3 where?!")?;
    }

    if node1_y > node2_y {
        println!("Flipping vertically...");
        // Flip vertically
        node_coords = node_coords.iter().map(|(node, [x, y])| 
            // Rotate clockwise:
            // x -> max_y - x
            // y -> max_x - y
            (*node, [*x, max_y - y])
        ).collect();

        [node2_x, node2_y] = node_coords.get(&2).copied().context("Node 2 where?!")?;
        [node3_x, node3_y] = node_coords.get(&3).copied().context("Node 3 where?!")?;
    }

    [node1_x, node1_y] = node_coords.get(&1).copied().context("Node 1 where?!")?;

    let x_offset: i32 = 47 - node1_x as i32;
    let y_offset: i32 = 30 - node1_y as i32;

    // Final check: if these don't match the puzzle writeup,
    // the answer *cannot* be correct.
    println!("Node 1 is at {},{}", node1_x as i32 + x_offset, node1_y as i32 + y_offset);
    println!("Node 2 is at {},{}", node2_x as i32 + x_offset, node2_y as i32 + y_offset);
    println!("Node 3 is at {},{}", node3_x as i32 + x_offset, node3_y as i32 + y_offset);

    let [node2026_x, node2026_y] = node_coords.get(&2026).copied().context("Node 2026 where?!")?;

    Ok(format!("{},{}", node2026_x as i32 + x_offset, node2026_y as i32 + y_offset))
}

fn main() -> Result<()> {
    let input = fs::read_to_string("input_files/day06.input.txt")?;
    let lines: Vec<&str> = input.lines().collect();
    let nodes = build_grid(&lines)?;

    let (part1_result, part1_time) = time_function(|| part1(nodes.clone()));
    let (part2_result, part2_time) = time_function(|| part2(nodes));

    println!(
        "Part 1 result: {}, took {part1_time} seconds",
        part1_result?
    );
    println!(
        "Part 2 result: {}, took {part2_time} seconds",
        part2_result?
    );

    Ok(())
}
