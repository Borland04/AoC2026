use std::{
    collections::{HashMap, HashSet},
    sync::LazyLock,
};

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

#[derive(Debug, PartialEq, Clone)]
enum Instruction {
    At(String, i32, i32),
    From(String, i32, i32, String),
    Between(String, String, String),
    Eq(String, String),
}

pub fn solve_1() -> String {
    let input = read_input(7, false);

    let mut memory: HashMap<String, (i32, i32)> = HashMap::new();
    let result = evaluate(SHOVEL, &input, &mut memory).unwrap_or_else(|err| panic!("{}", err));

    format!("{},{}", result.0, result.1)
}

pub fn solve_2() -> String {
    let input = read_input(7, false);

    let mut target_instructions: Vec<Instruction> = input
        .iter()
        .map(|i| parse_instruction(i).unwrap_or_else(|| panic!("Unable to parse instruction {i}")))
        .collect();

    insert_eq_instructions(&mut target_instructions);

    let mut memory: HashMap<String, (i32, i32)> = HashMap::new();
    let result = evaluate_v3(X, &target_instructions, &mut memory, &[])
        .unwrap_or_else(|err| panic!("{}", err));
    println!("{result:?}");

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
        _ => Err("Should not happen in puzzle 1".to_owned()),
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

impl PartialEq for Expr {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Var(l0), Self::Var(r0)) => l0 == r0,
            (Self::Literal(l0), Self::Literal(r0)) => l0 == r0,
            (Self::Negate(l0), Self::Negate(r0)) => l0 == r0,
            (Self::Sum(l0), Self::Sum(r0)) => {
                if l0.len() != r0.len() {
                    return false;
                }

                let mut r_clone = r0.clone();
                for l in l0 {
                    for ri in 0..r_clone.len() {
                        if &r_clone[ri] == l {
                            r_clone.swap_remove(ri);
                            continue;
                        }
                    }
                }

                r_clone.is_empty()
            }
            (Self::Mul2(l0), Self::Mul2(r0)) => l0 == r0,
            (Self::Div2(l0), Self::Div2(r0)) => l0 == r0,
            _ => false,
        }
    }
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
        //println!("DBG: parsing {target_instruction}");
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
        Expr::Negate(sub) => match simplify(*sub) {
            Expr::Sum(sub_sum) => Expr::Sum(
                sub_sum
                    .into_iter()
                    .map(|s| Expr::Negate(Box::new(s)))
                    .collect(),
            ),
            Expr::Negate(sub_negate) => *sub_negate,
            e => Expr::Negate(Box::new(e)),
        },
        Expr::Mul2(sub) => Expr::Mul2(Box::new(simplify(*sub))),
        Expr::Div2(sub) => Expr::Div2(Box::new(simplify(*sub))),
        Expr::Sum(sub) => {
            let flattened = sub
                .into_iter()
                .map(simplify)
                .fold(Vec::<Expr>::new(), |mut acc, e| {
                    match e {
                        Expr::Sum(mut sub_e) => acc.append(&mut sub_e),
                        _ => acc.push(e),
                    }
                    acc
                });
            Expr::Sum(flattened.to_owned())
        }
        _ => expr,
    }
}

fn insert_eq_instructions(instructions: &mut Vec<Instruction>) {
    let between_instructions: Vec<_> = instructions
        .iter()
        .filter(|i| matches!(i, Instruction::Between(_, _, _)))
        .cloned()
        .collect();

    for i in 0..between_instructions.len() - 1 {
        let l = &between_instructions[i];
        for r in between_instructions.iter().skip(i + 1) {
            match (l, r) {
                (Instruction::Between(nl, al, bl), Instruction::Between(nr, ar, br))
                    if nl == nr && al == ar =>
                {
                    instructions.push(Instruction::Eq(bl.clone(), br.clone()));
                }
                (Instruction::Between(nl, al, bl), Instruction::Between(nr, ar, br))
                    if nl == nr && bl == br =>
                {
                    instructions.push(Instruction::Eq(al.clone(), ar.clone()));
                }
                (Instruction::Between(nl, al, bl), Instruction::Between(nr, ar, br))
                    if al == ar && bl == br =>
                {
                    instructions.push(Instruction::Eq(nl.clone(), nr.clone()));
                }

                // Cross-relations (a to b and b to a)
                (Instruction::Between(nl, al, bl), Instruction::Between(nr, ar, br))
                    if nl == nr && al == br =>
                {
                    instructions.push(Instruction::Eq(ar.clone(), bl.clone()));
                }
                (Instruction::Between(nl, al, bl), Instruction::Between(nr, ar, br))
                    if nl == nr && bl == ar =>
                {
                    instructions.push(Instruction::Eq(al.clone(), br.clone()));
                }
                _ => {}
            }
        }
    }
}

fn evaluate_v3<'a>(
    target: &str,
    all_instructions: &'a [Instruction],
    memory: &mut HashMap<String, (i32, i32)>,
    visited_instructions: &[&'a Instruction],
) -> Result<(i32, i32), String> {
    //println!("# Evaluating {target}:");
    if memory.contains_key(target) {
        return Ok(memory[target]);
    }

    for instruction in all_instructions {
        if visited_instructions.contains(&instruction) {
            continue;
        }

        let mut new_visited = visited_instructions.to_owned();
        new_visited.push(instruction);
        let result = match instruction {
            // Direct instructions, where target == name
            Instruction::At(name, x, y) if *name == *target => Ok((*x, *y)),
            Instruction::From(name, dx, dy, from) if *name == *target => {
                //println!("Trying {instruction:?}");
                match evaluate_v3(from, all_instructions, memory, &new_visited) {
                    Ok((fx, fy)) => Ok((fx + dx, fy + dy)),
                    err => err,
                }
            }
            Instruction::Between(n, a, b) if *n == *target => {
                //println!("Trying {instruction:?}");
                match evaluate_v3(a, all_instructions, memory, &new_visited) {
                    Ok((ax, ay)) => match evaluate_v3(b, all_instructions, memory, &new_visited) {
                        Ok((bx, by)) => Ok(((ax + bx) / 2, (ay + by) / 2)),
                        err => err,
                    },
                    err => err,
                }
            }
            Instruction::Eq(n, n2) if *n == *target => {
                //println!("Trying {instruction:?}");
                evaluate_v3(n2, all_instructions, memory, &new_visited)
            }
            Instruction::Eq(n, n2) if *n2 == *target => {
                //println!("Trying {instruction:?}");
                evaluate_v3(n, all_instructions, memory, &new_visited)
            }

            // Inderect Instructions
            Instruction::From(name, dx, dy, from) if *from == *target => {
                //println!("Trying {instruction:?}");
                match evaluate_v3(name, all_instructions, memory, &new_visited) {
                    Ok((nx, ny)) => Ok((nx - dx, ny - dy)),
                    err => err,
                }
            }
            Instruction::Between(n, a, b) if *a == *target => {
                //println!("Trying {instruction:?}");
                match evaluate_v3(n, all_instructions, memory, &new_visited) {
                    Ok((nx, ny)) => match evaluate_v3(b, all_instructions, memory, &new_visited) {
                        Ok((bx, by)) => Ok((nx * 2 - bx, ny * 2 - by)),
                        err => err,
                    },
                    err => err,
                }
            }
            Instruction::Between(n, a, b) if *b == *target => {
                //println!("Trying {instruction:?}");
                match evaluate_v3(n, all_instructions, memory, &new_visited) {
                    Ok((nx, ny)) => match evaluate_v3(a, all_instructions, memory, &new_visited) {
                        Ok((ax, ay)) => Ok((nx * 2 - ax, ny * 2 - ay)),
                        err => err,
                    },
                    err => err,
                }
            }
            _ => {
                continue;
            }
        };

        //println!("Tried {instruction:?}. Succeed - {}", result.is_ok());

        if let Ok(pos) = result {
            memory.insert(target.to_owned(), pos);
            return result;
        }
    }

    Err(format!("Failed to evaluate {target}"))
}
