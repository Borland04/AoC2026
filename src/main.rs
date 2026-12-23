#![allow(dead_code)]

mod days;
pub mod util;

fn main() {}

// Run Solutions for a specific day:
// `cargo test d01 -- --nocapture`

#[cfg(test)]
mod tests {
    use super::days::*;

    // # D01

    #[test]
    fn d01_1() {
        let result = d01::solve_1();
        println!("🦜 D01 S1: {result}");
    }

    #[test]
    fn d01_2() {
        let result = d01::solve_2();
        println!("🦜 D01 S2: {result}");
    }

    // # D02

    #[test]
    fn d02_1() {
        let result = d02::solve_1();
        println!("🦜 D02 S1: {result}");
    }

    #[test]
    fn d02_2() {
        let result = d02::solve_2();
        println!("🦜 D02 S2: {result}");
    }

    // # D03

    #[test]
    fn d03_1() {
        let result = d03::solve_1();
        println!("🦜 D03 S1: {result}");
    }

    #[test]
    fn d03_2() {
        let result = d03::solve_2();
        println!("🦜 03 S2: {result}");
    }

    // # D04

    #[test]
    fn d04_1() {
        let result = d04::solve_1();
        println!("🦜 D04 S1: {result}");
    }

    #[test]
    fn d04_2() {
        let result = d04::solve_2();
        println!("🦜 04 S2: {result}");
    }

    // # D05

    #[test]
    fn d05_1() {
        let result = d05::solve_1();
        println!("🦜 D05 S1: {result}");
    }

    #[test]
    fn d05_2() {
        let result = d05::solve_2();
        println!("🦜 05 S2: {result}");
    }

    // # D06

    #[test]
    fn d06_1() {
        let result = d06::solve_1();
        println!("🦜 D06 S1: {result}");
    }

    #[test]
    fn d06_2() {
        let result = d06::solve_2();
        println!("🦜 06 S2: {result}");
    }

    // # D07

    #[test]
    fn d07_1() {
        let result = d07::solve_1();
        println!("🦜 D07 S1: {result}");
    }

    #[test]
    fn d07_2() {
        let result = d07::solve_2();
        println!("🦜 07 S2: {result}");
    }

    // # D08

    #[test]
    fn d08_1() {
        let result = d08::solve_1();
        println!("🦜 D08 S1: {result}");
    }

    #[test]
    fn d08_2() {
        let result = d08::solve_2();
        println!("🦜 08 S2: {result}");
    }

    // # D09

    #[test]
    fn d09_1() {
        let result = d09::solve_1();
        println!("🦜 D09 S1: {result}");
    }

    #[test]
    fn d09_2() {
        let result = d09::solve_2();
        println!("🦜 09 S2: {result}");
    }

    // # D10

    #[test]
    fn d10_1() {
        let result = d10::solve_1();
        println!("🦜 D10 S1: {result}");
    }

    #[test]
    fn d10_2() {
        let result = d10::solve_2();
        println!("🦜 10 S2: {result}");
    }
    // # D11

    #[test]
    fn d11_1() {
        let result = d11::solve_1();
        println!("🦜 D11 S1: {result}");
    }

    #[test]
    fn d11_2() {
        let result = d11::solve_2();
        println!("🦜 11 S2: {result}");
    }
}
