use std::{collections::HashMap, sync::LazyLock};

use crate::util::read_input;
use WalkResult::*;

enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(PartialEq)]
enum WalkResult {
    Strict,
    Any,
    Blocked,
}

static COST: LazyLock<HashMap<char, u32>> =
    LazyLock::new(|| HashMap::from([('|', 2), ('-', 3), ('F', 5), ('7', 7), ('L', 11), ('J', 13)]));

pub fn solve_1() -> String {
    let input = read_input(9, false);

    let mut map: Vec<Vec<char>> = input.iter().map(|row| row.chars().collect()).collect();
    let w = map[0].len();
    let h = map.len();

    deduce_map(&mut map, w, h);

    let map_str = map
        .iter()
        .map(|row| row.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");

    println!("Result map:\n{map_str}");

    let result = calculate_cost(&map, w, h);

    result.to_string()
}

pub fn solve_2() -> String {
    let input = read_input(9, true);

    let mut map: Vec<Vec<char>> = input.iter().map(|row| row.chars().collect()).collect();
    let w = map[0].len();
    let h = map.len();

    collapse_map(&mut map, w, h).unwrap_or_else(|e| panic!("Unable to collapse a map"));

    let map_str = map
        .iter()
        .map(|row| row.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");

    println!("Result map:\n{map_str}");

    //let result = calculate_cost(&map, w, h);

    //result.to_string()
    todo!()
}

fn deduce_map(map: &mut [Vec<char>], w: usize, h: usize) {
    let mut should_do_another_round = true;

    while should_do_another_round {
        should_do_another_round = false;

        for y in 0..h {
            for x in 0..w {
                let current_trace = map[y][x];
                if current_trace == '.' {
                    let l = if x == 0 { '#' } else { map[y][x - 1] };
                    let r = if x == w - 1 { '#' } else { map[y][x + 1] };
                    let u = if y == 0 { '#' } else { map[y - 1][x] };
                    let d = if y == h - 1 { '#' } else { map[y + 1][x] };

                    let was_changed = match (
                        try_walk_to(l, Direction::Right),
                        try_walk_to(r, Direction::Left),
                        try_walk_to(u, Direction::Down),
                        try_walk_to(d, Direction::Up),
                    ) {
                        (Strict, Strict, _, _) | (_, _, Blocked, Blocked) => {
                            map[y][x] = '-';
                            true
                        }

                        (_, _, Strict, Strict) | (Blocked, Blocked, _, _) => {
                            map[y][x] = '|';
                            true
                        }
                        (_, Strict, _, Strict) | (Blocked, _, Blocked, _) => {
                            map[y][x] = 'F';
                            true
                        }
                        (Strict, _, _, Strict) | (_, Blocked, Blocked, _) => {
                            map[y][x] = '7';
                            true
                        }
                        (Strict, _, Strict, _) | (_, Blocked, _, Blocked) => {
                            map[y][x] = 'J';
                            true
                        }
                        (_, Strict, Strict, _) | (Blocked, _, _, Blocked) => {
                            map[y][x] = 'L';
                            true
                        }
                        _ => false,
                    };

                    if was_changed {
                        should_do_another_round = true;
                    }
                }
            }
        }
    }
}

fn try_walk_to(to: char, from_direction: Direction) -> WalkResult {
    #[allow(clippy::match_like_matches_macro)]
    match (to, from_direction) {
        ('.', _) => WalkResult::Any,

        ('|', Direction::Up) => WalkResult::Strict,
        ('|', Direction::Down) => WalkResult::Strict,
        ('-', Direction::Left) => WalkResult::Strict,
        ('-', Direction::Right) => WalkResult::Strict,

        ('J', Direction::Up) => WalkResult::Strict,
        ('J', Direction::Left) => WalkResult::Strict,

        ('L', Direction::Up) => WalkResult::Strict,
        ('L', Direction::Right) => WalkResult::Strict,

        ('7', Direction::Down) => WalkResult::Strict,
        ('7', Direction::Left) => WalkResult::Strict,

        ('F', Direction::Down) => WalkResult::Strict,
        ('F', Direction::Right) => WalkResult::Strict,

        _ => WalkResult::Blocked,
    }
}

fn calculate_cost(map: &[Vec<char>], w: usize, h: usize) -> u64 {
    let mut result = 0;
    for y in 0..h {
        for x in 0..w {
            let cell = map[y][x];
            let cell_cost = COST
                .get(&cell)
                .map(|&raw_cost| raw_cost as u64 * (1 + y as u64 + x as u64 * 1000))
                .unwrap_or(0);

            result += cell_cost;
        }
    }

    result
}

fn collapse_map(map: &mut [Vec<char>], w: usize, h: usize) -> Result<(), String> {
    let mut collapse_candidate_cell: Option<(usize, usize, Vec<char>)> = None;

    for y in 0..h {
        for x in 0..w {
            let current_cell = map[y][x];
            if current_cell == '.' {
                let options = collapse_cell(map, w, h, x, y).ok_or(format!(
                    "Invalid state at [{},{}] - no available options",
                    x, y
                ))?;
                match collapse_candidate_cell {
                    None => collapse_candidate_cell = Some((x, y, options)),
                    Some((_, _, candidate_options)) if options.len() < candidate_options.len() => {
                        collapse_candidate_cell = Some((x, y, options))
                    }
                    _ => {}
                }
            }
        }
    }

    if let Some((x, y, options)) = collapse_candidate_cell {
        for o in &options {
            map[y][x] = *o;
            let sub_result = collapse_map(map, w, h);
            if sub_result.is_ok() {
                return Ok(());
            }
        }

        // Cleanup after ourselves
        map[y][x] = '.';
        Err(format!(
            "Tried all {} options for [{}, {}] but none were successful",
            options.len(),
            x,
            y,
        ))
    } else {
        Ok(())
    }
}

// Returns `None` if current cell is '.', but no valid options available
// For Determined cells ('.') returns empty array
fn collapse_cell(map: &[Vec<char>], w: usize, h: usize, x: usize, y: usize) -> Option<Vec<char>> {
    let current_trace = map[y][x];
    if current_trace != '.' {
        return Some(vec![]);
    }

    let l = if x == 0 { '#' } else { map[y][x - 1] };
    let r = if x == w - 1 { '#' } else { map[y][x + 1] };
    let u = if y == 0 { '#' } else { map[y - 1][x] };
    let d = if y == h - 1 { '#' } else { map[y + 1][x] };

    let l_walk = try_walk_to(l, Direction::Right);
    let r_walk = try_walk_to(r, Direction::Left);
    let u_walk = try_walk_to(u, Direction::Down);
    let d_walk = try_walk_to(d, Direction::Up);

    let mut result = vec!['-', '|', 'F', '7', 'J', 'L'];
    if l_walk == Strict {
        result.retain(|c| ['-', '7', 'J'].contains(c));
    }
    if r_walk == Strict {
        result.retain(|c| ['-', 'F', 'L'].contains(c));
    }
    if u_walk == Strict {
        result.retain(|c| ['|', 'L', 'J'].contains(c));
    }
    if d_walk == Strict {
        result.retain(|c| ['|', '7', 'F'].contains(c));
    }

    if l_walk == Blocked {
        result.retain(|c| !['-', '7', 'J'].contains(c));
    }
    if r_walk == Blocked {
        result.retain(|c| !['-', 'F', 'L'].contains(c));
    }
    if u_walk == Blocked {
        result.retain(|c| !['|', 'L', 'J'].contains(c));
    }
    if d_walk == Blocked {
        result.retain(|c| !['|', '7', 'F'].contains(c));
    }

    if result.is_empty() {
        None
    } else {
        Some(result)
    }
}
