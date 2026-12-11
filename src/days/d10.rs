use std::{
    collections::{HashMap, VecDeque},
    hash::Hash,
};

use crate::util::read_input;

use Cell::*;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cell {
    Crystal,
    Path,
}

type Position = (usize, usize); // (x, y)

struct Map {
    map: Vec<Vec<Cell>>, // [y, x]
    width: usize,
    height: usize,
    robots: Vec<Position>,
    shelters: Vec<Position>,
}

pub fn solve_1() -> String {
    let input = read_input(10, false);

    let maps_raw: Vec<&[String]> = input.split(|line| line.is_empty()).collect();
    let maps: Vec<Map> = maps_raw.iter().map(|&m| read_map(m)).collect();

    let mut result = 1_u128;
    for map in maps {
        let mut all_costs: HashMap<Position, HashMap<Position, u32>> = HashMap::new();
        for robot in &map.robots {
            all_costs.insert(*robot, build_cost_map(*robot, &map));
        }

        let map_cost = calculate_map_cost(&map, &all_costs);
        println!("{}", map_cost);
        result *= map_cost as u128;
    }

    result.to_string()
}

pub fn solve_2() -> String {
    let input = read_input(todo!(), true);

    todo!();
}

fn read_map(map: &[String]) -> Map {
    let w = map[0].len();
    let h = map.len();

    let mut result = Map {
        map: Vec::new(),
        width: w,
        height: h,
        robots: Vec::new(),
        shelters: Vec::new(),
    };

    for (y, row) in map.iter().enumerate() {
        result.map.push([Path].repeat(w));
        for (x, c) in row.chars().enumerate() {
            if c == '#' {
                result.map[y][x] = Crystal;
            }

            if c == '@' {
                result.robots.push((x, y));
            }
            if c == 'S' {
                result.shelters.push((x, y));
            }
        }
    }

    result
}

fn build_cost_map(start: Position, map: &Map) -> HashMap<Position, u32> {
    let mut result = HashMap::new();

    let mut to_visit = VecDeque::from(vec![(start, 0_u32)]);

    while !to_visit.is_empty() {
        let (current_pos, cost) = to_visit.pop_front().unwrap();
        let should_visit = result
            .get(&current_pos)
            .map(|existing_cost| cost < *existing_cost)
            .unwrap_or(true);

        if should_visit {
            result.insert(current_pos, cost);

            let next_cost = cost + 1;
            let next_points = next_points(current_pos, map);
            for p in next_points {
                to_visit.push_back((p, next_cost));
            }
        }
    }

    result
}

fn next_points((x, y): Position, map: &Map) -> Vec<Position> {
    let mut result = vec![];

    let is_path = |&(x, y): &(usize, usize)| map.map[y][x] == Path;
    if x > 0 {
        let pos = (x - 1, y);
        if is_path(&pos) {
            result.push(pos);
        }
    }
    if x < map.width - 1 {
        let pos = (x + 1, y);
        if is_path(&pos) {
            result.push(pos);
        }
    }

    if y > 0 {
        let pos = (x, y - 1);
        if is_path(&pos) {
            result.push(pos);
        }
    }
    if y < map.height - 1 {
        let pos = (x, y + 1);
        if is_path(&pos) {
            result.push(pos);
        }
    }

    result
}

fn calculate_map_cost(map: &Map, costs: &HashMap<Position, HashMap<Position, u32>>) -> u32 {
    _calculate_map_cost(&map.robots, &map.shelters, costs)
}

fn _calculate_map_cost(
    robots: &[Position],
    shelters: &[Position],
    all_costs: &HashMap<Position, HashMap<Position, u32>>,
) -> u32 {
    if robots.is_empty() {
        return 0;
    }

    let mut new_robots = robots.to_owned();

    let robot = new_robots.pop().unwrap();
    let empty_hashmap = HashMap::default();
    let costs = all_costs.get(&robot).unwrap_or(&empty_hashmap);

    let robot_shelters: Vec<(Position, u32)> = shelters
        .iter()
        .flat_map(|s| costs.get(s).map(|&c| (*s, c)))
        .collect();

    if robot_shelters.is_empty() {
        println!("WARNING: has some robots without accessible shelters");
        return u32::MAX;
    }

    let mut result = u32::MAX;
    for (shelter, s_cost) in robot_shelters {
        let mut new_shelters = shelters.to_owned();
        new_shelters.retain(|s| *s != shelter);
        let cost = s_cost + _calculate_map_cost(&new_robots, &new_shelters, all_costs);

        if cost < result {
            result = cost;
        }
    }

    result
}
