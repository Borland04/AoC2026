use std::sync::LazyLock;

use crate::util::read_input;
use regex::{Match, Regex};

static TARGET_ITEM_ID: i128 = 2026;

static PLUS_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"acc = acc \+ ([\+-]?\d+)").unwrap());
static MINUS_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"acc = ([\+-]?\d+) - acc").unwrap());
static IF_LESS_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"if acc < ([\+-]?\d+)").unwrap());
static IF_MORE_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"if acc > ([\+-]?\d+)").unwrap());

#[derive(Clone, Copy, Debug)]
enum Cmd {
    Plus(i128),
    Minus(i128),
}

#[derive(Clone, Copy, Debug)]
enum Cond {
    IfLess(i128),
    IfMore(i128),
}

#[derive(Clone, Copy, Debug)]
struct Command {
    cmd: Cmd,
    cond: Option<Cond>,
}

pub fn solve_1() -> String {
    let input = read_input(11, false);

    let mut result = TARGET_ITEM_ID;
    for row in input {
        let cmd = parse_command(&row);
        result = apply_cmd(result, &cmd);
    }

    result.to_string()
}

pub fn solve_2() -> String {
    let input = read_input(11, true);

    todo!();
}

fn parse_command(cmd: &str) -> Command {
    let (cmd_base, cmd_suffix) = {
        if let Some(groups) = PLUS_REGEX.captures(cmd) {
            let suffix = cmd.trim_start_matches(&groups[0]);

            (
                Cmd::Plus(
                    extract_n(groups.get(1))
                        .unwrap_or_else(|| panic!("Unexpected shape of a plus command {cmd}")),
                ),
                suffix,
            )
        } else if let Some(groups) = MINUS_REGEX.captures(cmd) {
            let suffix = cmd.trim_start_matches(&groups[0]);

            (
                Cmd::Minus(
                    extract_n(groups.get(1))
                        .unwrap_or_else(|| panic!("Unexpected shape of minus command {cmd}")),
                ),
                suffix,
            )
        } else {
            panic!("Unknown command: {cmd}")
        }
    };

    let cmd_cond: Option<Cond> = {
        if cmd_suffix.trim().is_empty() {
            None
        } else if let Some(groups) = IF_LESS_REGEX.captures(cmd_suffix) {
            Some(Cond::IfLess(extract_n(groups.get(1)).unwrap_or_else(
                || panic!("Unexpected shape of 'if less' condition in command {cmd}"),
            )))
        } else if let Some(groups) = IF_MORE_REGEX.captures(cmd_suffix) {
            Some(Cond::IfMore(extract_n(groups.get(1)).unwrap_or_else(
                || panic!("Unexpected shape of 'if less' condition in command {cmd}"),
            )))
        } else {
            panic!("Unexpected shape of 'if' condition in command {cmd}")
        }
    };

    Command {
        cmd: cmd_base,
        cond: cmd_cond,
    }
}

fn extract_n(n_group: Option<Match<'_>>) -> Option<i128> {
    if let Some(n_match) = n_group {
        let n = n_match
            .as_str()
            .parse()
            .expect("Unexpected shape of n inside command {cmd}");

        Some(n)
    } else {
        None
    }
}

fn apply_cmd(acc: i128, cmd: &Command) -> i128 {
    if let Some(cond) = cmd.cond
        && !is_matches_condition(acc, &cond)
    {
        return acc;
    }

    match cmd.cmd {
        Cmd::Plus(n) => acc + n,
        Cmd::Minus(n) => n - acc,
    }
}

fn is_matches_condition(acc: i128, condition: &Cond) -> bool {
    match condition {
        Cond::IfLess(n) => acc < *n,
        Cond::IfMore(n) => acc > *n,
    }
}
