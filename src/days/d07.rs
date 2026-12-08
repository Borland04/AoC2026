use std::{cmp::Ordering, collections::HashMap, sync::LazyLock};

use regex::Regex;

use crate::util::read_input;

static AT_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([A-Z]+) is at (\d+),(\d+)$").unwrap());
static FROM_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([A-Z]+) is ([+-]\d+),([+-]\d+) from ([A-Z]+)$").unwrap());
static BETWEEN_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$").unwrap());

static SHOVEL: &str = "SHOVEL";
static X: &str = "X";

#[derive(Debug)]
enum Instruction {
    At(String, i32, i32),
    From(String, i32, i32, String),
    Between(String, String, String),
}

pub fn solve_1() -> String {
    let input = read_input(7, false);

    let mut memory: HashMap<String, (i32, i32)> = HashMap::new();
    let result = evaluate(SHOVEL, &input, &mut memory).unwrap_or_else(|err| panic!("{}", err));

    format!("{},{}", result.0, result.1)
}

pub fn solve_2() -> String {
    let input = read_input(7, false);

    let mut memory: HashMap<String, (i32, i32)> = HashMap::new();
    let result = evaluate(X, &input, &mut memory).unwrap_or_else(|err| panic!("{}", err));

    format!("{},{}", result.0, result.1)
}

fn parse_instruction(instruction: &str) -> Option<Instruction> {
    let at_match = AT_REGEX.captures(instruction);
    if let Some(at) = at_match {
        let name = at.get(1).unwrap().as_str();
        let x: i32 = at.get(2).unwrap().as_str().parse().unwrap();
        let y: i32 = at.get(3).unwrap().as_str().parse().unwrap();

        return Some(Instruction::At(name.to_owned(), x, y));
    }

    let from_match = FROM_REGEX.captures(instruction);
    if let Some(from) = from_match {
        let name = from.get(1).unwrap().as_str();
        let dx: i32 = from.get(2).unwrap().as_str().parse().unwrap();
        let dy: i32 = from.get(3).unwrap().as_str().parse().unwrap();
        let from_name = from.get(4).unwrap().as_str();

        return Some(Instruction::From(
            name.to_owned(),
            dx,
            dy,
            from_name.to_owned(),
        ));
    }

    let between_match = BETWEEN_REGEX.captures(instruction);
    if let Some(between) = between_match {
        let name = between.get(1).unwrap().as_str();
        let a = between.get(2).unwrap().as_str();
        let b = between.get(3).unwrap().as_str();

        return Some(Instruction::Between(
            name.to_owned(),
            a.to_owned(),
            b.to_owned(),
        ));
    }

    None
}

fn evaluate(
    target: &str,
    all_instructions: &[String],
    memory: &mut HashMap<String, (i32, i32)>,
) -> Result<(i32, i32), String> {
    if memory.contains_key(target) {
        return Ok(memory.get(target).unwrap().to_owned());
    }

    let target_instruction = all_instructions
        .iter()
        .find(|i| i.starts_with((target.to_owned() + " ").as_str()))
        .ok_or(format!("Unable to find instruction for {target}"))
        .and_then(|i| parse_instruction(i).ok_or(format!("Unable to parse instruction {i}")))?;

    let result = match target_instruction {
        // Direct instructions, where target == name
        Instruction::At(_, x, y) => Ok((x, y)),
        Instruction::From(_, dx, dy, from) => match evaluate(&from, all_instructions, memory) {
            Ok((fx, fy)) => Ok((fx + dx, fy + dy)),
            err => err,
        },
        Instruction::Between(_, a, b) => match evaluate(&a, all_instructions, memory) {
            Ok((ax, ay)) => match evaluate(&b, all_instructions, memory) {
                Ok((bx, by)) => Ok(((ax + bx) / 2, (ay + by) / 2)),
                err => err,
            },
            err => err,
        },
    };

    if let Ok(res) = result {
        memory.insert(target.to_owned(), res);
    }

    result
}

#[derive(Debug, Clone)]
enum Expr {
    Var(String),
    Literal((i32, i32)),
    Negate(Box<Expr>),
    Sum(Vec<Expr>),
    Mul2(Box<Expr>),
    Div2(Box<Expr>),
}

fn evaluate_v2<'a>(
    target: &str,
    all_instructions: &'a [String],
    visited_instructions: &[&'a str],
) -> Vec<Expr> {
    let target_instructions: Vec<_> = all_instructions
        .iter()
        .filter(|i| {
            let mut words = i.split(" ");
            words.any(|w| w == target)
        })
        .filter(|&i| !visited_instructions.contains(&i.as_str()))
        .collect();

    let mut result = vec![Expr::Var(target.to_owned())];

    for target_instruction in target_instructions {
        let mut new_visited = visited_instructions.to_owned();
        new_visited.push(target_instruction);

        let instruction = parse_instruction(target_instruction)
            .unwrap_or_else(|| panic!("Unable to parse instruction {target_instruction}"));

        let sub_results = match instruction {
            // Direct instructions
            Instruction::At(_, x, y) => {
                vec![Expr::Literal((x, y))]
            }
            Instruction::From(name, dx, dy, from) if *target == name => {
                let sub_exprs = evaluate_v2(&from, all_instructions, &new_visited);
                sub_exprs
                    .into_iter()
                    .map(|se| Expr::Sum(vec![se, Expr::Literal((dx, dy))]))
                    .collect()
            }

            Instruction::Between(name, a, b) if *target == name => {
                let a_exprs = evaluate_v2(&a, all_instructions, &new_visited);
                let b_exprs = evaluate_v2(&b, all_instructions, &new_visited);

                let mut subs = Vec::new();
                for ae in &a_exprs {
                    for be in &b_exprs {
                        subs.push(Expr::Div2(Box::new(Expr::Sum(vec![
                            ae.clone(),
                            be.clone(),
                        ]))));
                    }
                }
                subs
            }
            _ => todo!(),
        };

        for sub in sub_results {
            let simplified = simplify(sub);
            if let Expr::Literal(_) = simplified {
                return vec![simplified];
            }

            result.push(simplified);
        }
    }

    result
}

fn simplify(expr: Expr) -> Expr {
    match expr {
        Expr::Var(_) => expr,
        Expr::Literal(_) => expr,
        Expr::Negate(sub) => match simplify(*sub) {
            Expr::Literal((x, y)) => Expr::Literal((-1 * x, -1 * y)),
            s => Expr::Negate(Box::new(s)),
        },
        Expr::Mul2(sub) => Expr::Mul2(Box::new(simplify(*sub))),
        Expr::Div2(sub) => Expr::Div2(Box::new(simplify(*sub))),
        Expr::Sum(sub) => {
            let ss: Vec<_> = sub.into_iter().map(|s| simplify(s)).collect();
            let mut new_sub = Vec::new();

            simplify
        }
    }
}
