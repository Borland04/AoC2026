use std::collections::HashMap;

use crate::util::read_input;

static PATH: &str = "roygbv";

pub fn solve_1() -> String {
    let input = read_input(2, false);
    let path_chars = PATH.chars().collect::<Vec<_>>();
    let program = input.first().expect("Input cannot be empty");

    let mut current_pos: usize = 0;
    let mut result: u32 = 0;
    for point in program.chars() {
        let traveled = travel(&path_chars, current_pos, point);
        result += traveled as u32;
        current_pos = new_current_pos(current_pos, traveled, PATH.len())
    }

    result.to_string()
}

pub fn solve_2() -> String {
    let input = read_input(2, false);
    let path_chars = PATH.chars().collect::<Vec<_>>();
    let program = input.first().expect("Input cannot be empty");

    let mut program_map = program
        .chars()
        .fold(HashMap::<char, u32>::new(), |mut acc, p| {
            let count = acc.entry(p).or_insert(0);
            *count += 1;
            acc
        });

    let mut current_pos: usize = 0;
    let mut result_program: Vec<char> = vec![];
    let mut result: u32 = 0;

    while !program_map.is_empty() {
        let (&next_waypoint, traveled) = program_map
            .keys()
            .map(|p| (p, travel(&path_chars, current_pos, *p)))
            .max_by_key(|(_, traveled)| *traveled)
            .expect("Unexpectedly no next waypoint found")
            .to_owned();

        result_program.push(next_waypoint);
        result += traveled as u32;
        current_pos = new_current_pos(current_pos, traveled, PATH.len());

        // Cleanup program map in case we're out of this particular char
        let new_count = program_map
            .entry(next_waypoint)
            .and_modify(|c| *c -= 1)
            .or_insert(0);
        if 0.eq(new_count) {
            program_map.remove(&next_waypoint);
        }
    }

    result.to_string()
}

fn travel(path: &[char], current_pos: usize, waypoint: char) -> usize {
    for i in (current_pos + 1)..path.len() {
        if waypoint.eq(&path[i]) {
            return i - current_pos;
        }
    }

    // Did not find walking straight. Wrap up to the beginning of a path
    for i in 0..=current_pos {
        if waypoint.eq(&path[i]) {
            return (path.len() - current_pos) + i;
        }
    }

    panic!("Waypoint {waypoint} not found in a path")
}

fn new_current_pos(current_pos: usize, traveled: usize, path_size: usize) -> usize {
    (current_pos + traveled) % path_size
}
