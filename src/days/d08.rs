use crate::util::read_input;

pub fn solve_1() -> String {
    let input = read_input(8, false);
    let (seed, pwd_start, pwd_len) = if let [seed_line, start_line, len_line] = input.as_slice() {
        let (_, seed) = seed_line
            .split_once(":")
            .unwrap_or_else(|| panic!("Incorrect shape of seed line: {seed_line}"));

        let (_, start_str) = start_line
            .split_once(":")
            .unwrap_or_else(|| panic!("Incorrect shape of password start line: {start_line}"));
        let start = start_str.trim().parse::<usize>().unwrap_or_else(|_| {
            panic!("Incorrect shape of password start: expected a number, but got {start_str}")
        });

        let (_, len_str) = len_line
            .split_once(":")
            .unwrap_or_else(|| panic!("Incorrect shape of password length line: {len_line}"));
        let len = len_str.trim().parse::<usize>().unwrap_or_else(|_| {
            panic!("Incorrect shape of password length: expected a number, but got {len_str}")
        });

        (seed.trim().to_owned(), start, len)
    } else {
        panic!("Incorrect shape of input")
    };

    let string = generate_string(&seed, pwd_start + pwd_len);
    let pwd: String = string[pwd_start - 1..pwd_start + pwd_len - 1]
        .iter()
        .collect();

    pwd
}

pub fn solve_2() -> String {
    let input = read_input(8, false);
    let (seed, mut pwd_start, pwd_len) = if let [seed_line, start_line, len_line] = input.as_slice()
    {
        let (_, seed) = seed_line
            .split_once(":")
            .unwrap_or_else(|| panic!("Incorrect shape of seed line: {seed_line}"));

        let (_, start_str) = start_line
            .split_once(":")
            .unwrap_or_else(|| panic!("Incorrect shape of password start line: {start_line}"));
        let start = start_str.trim().parse::<usize>().unwrap_or_else(|_| {
            panic!("Incorrect shape of password start: expected a number, but got {start_str}")
        });

        let (_, len_str) = len_line
            .split_once(":")
            .unwrap_or_else(|| panic!("Incorrect shape of password length line: {len_line}"));
        let len = len_str.trim().parse::<usize>().unwrap_or_else(|_| {
            panic!("Incorrect shape of password length: expected a number, but got {len_str}")
        });

        (seed.trim().to_owned(), start, len)
    } else {
        panic!("Incorrect shape of input")
    };

    pwd_start += 100_000_000_000_000;

    let string = generate_string(&seed, pwd_start + pwd_len);
    let pwd: String = string[pwd_start - 1..pwd_start + pwd_len - 1]
        .iter()
        .collect();

    pwd
}

fn generate_string(seed: &str, required_len: usize) -> Vec<char> {
    let mut result: Vec<char> = Vec::new();
    result.append(seed.chars().collect::<Vec<_>>().as_mut());

    let mut step: usize = 1;
    while result.len() < required_len {
        println!("[Step {step}]: current length - {:15}", result.len());
        let idx = step - 1;
        let end_idx = idx + step - 1;

        for i in (idx..=end_idx).rev() {
            let c = result[i];
            result.push(c);
        }

        step += 1;
    }

    result
}
