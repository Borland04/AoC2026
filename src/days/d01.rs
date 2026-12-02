use std::collections::HashMap;

use crate::util::read_input;

pub fn solve_1() -> String {
    let input = read_input(1, false);

    let count_map = input
        .iter()
        .fold(HashMap::<&str, u32>::new(), |mut acc, it| {
            let count = acc.entry(it).or_insert(0);
            *count += 1;
            acc
        });

    let mut sorted_counts = count_map.iter().map(|(&k, v)| (k, v)).collect::<Vec<_>>();
    sorted_counts.sort_by_key(|kv| kv.1);

    let ids = sorted_counts.iter().rev().take(3).collect::<Vec<_>>();
    println!("ids: {ids:?}");

    let result = ids
        .iter()
        .map(|kv| {
            kv.0.parse::<i32>()
                .expect("Input must contain only numbers")
        })
        .product::<i32>();

    result.to_string()
}

pub fn solve_2() -> String {
    let input = read_input(1, false);

    let count_map = input
        .iter()
        .fold(HashMap::<&str, u32>::new(), |mut acc, it| {
            let count = acc.entry(it).or_insert(0);
            *count += 1;
            acc
        });

    let mut sorted_counts = count_map.iter().map(|(&k, v)| (k, v)).collect::<Vec<_>>();
    sorted_counts.sort_by_key(|kv| kv.1);

    let ids = sorted_counts.iter().take(3).collect::<Vec<_>>();
    println!("ids: {ids:?}");

    let result = ids
        .iter()
        .map(|kv| {
            kv.0.parse::<i32>()
                .expect("Input must contain only numbers")
        })
        .product::<i32>();

    result.to_string()
}
