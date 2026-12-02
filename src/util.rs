use std::fs::read_to_string;

pub fn read_input(day_number: u8, example: bool) -> Vec<String> {
    let file_path = if !example {
        format!("./inputs/day_{day_number}.txt")
    } else {
        format!("./inputs/day_{day_number}.example.txt")
    };

    read_to_string(file_path)
        .unwrap_or_else(|_| panic!("Cannot read day {day_number} input"))
        .lines()
        .map(|s| s.to_owned())
        .collect()
}
