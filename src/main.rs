#![allow(dead_code)]

mod days;
pub mod util;

fn main() {}

// Run Solutions for a specific day:
// `cargo test d01 -- --nocapture`

#[cfg(test)]
mod tests {
    use super::days;

    #[test]
    fn d01_1() {
        let result = days::d01::solve_1();
        println!("D01 S1: {result}");
    }

    #[test]
    fn d01_2() {
        let result = days::d01::solve_2();
        println!("D01 S2: {result}");
    }
}
