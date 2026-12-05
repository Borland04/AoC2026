use std::{collections::HashSet, ops::Div};

use crate::util::read_input;

#[derive(Debug, Clone, Copy)]
enum Command {
    Append(u8),
    Mul(u8),
    Div(u8),
    Replace(char, char),
    Oct,
    Bksp,
}

pub fn solve_1() -> String {
    let input = read_input(5, false);

    let commands_str: Vec<&str> = input
        .first()
        .expect("Input cannot be empty")
        .split(" ")
        .collect();

    let commands: Vec<Command> = commands_str
        .iter()
        .map(|&f| parse_command(f).expect(format!("Unexpected shape of command {f}").as_str()))
        .collect();

    let mut sequences = vec![];
    for l in 1..=3 {
        let mut l_seqs = generate_command_sequences(&commands, l, vec![]);
        sequences.append(&mut l_seqs);
    }

    let mut result: u32 = 0;
    let mut used_results: HashSet<String> = HashSet::new();
    used_results.insert("0".to_owned());
    for seq in sequences {
        let mut state = "0".to_owned();

        for cmd in &seq {
            state = invoke_command(&state, cmd);
        }

        if !used_results.contains(&state) {
            println!("{state}: {seq:?}");
            used_results.insert(state.clone());
            result += state
                .parse::<u32>()
                .expect(format!("Unexpected shape of a result state {state}").as_str());
        }
    }

    result.to_string()
}

pub fn solve_2() -> String {
    let input = read_input(5, false);

    let commands_str: Vec<&str> = input
        .first()
        .expect("Input cannot be empty")
        .split(" ")
        .collect();

    let commands: Vec<Command> = commands_str
        .iter()
        .map(|&f| parse_command(f).expect(format!("Unexpected shape of command {f}").as_str()))
        .collect();

    let result = traverse_commands(&commands);

    result
        .iter()
        .map(|r| {
            r.parse::<u32>()
                .expect(format!("Unexpected shape of state {r}").as_str())
        })
        .sum::<u32>()
        .to_string()
}

fn parse_command(cmd_raw: &str) -> Option<Command> {
    // Remove square brackets
    let cmd = &cmd_raw[1..(cmd_raw.len() - 1)];

    if cmd.chars().all(|c| c.is_ascii_digit()) {
        return Some(Command::Append(cmd.parse::<u8>().unwrap()));
    }
    if let Some(digit) = cmd.strip_prefix("*") {
        return Some(Command::Mul(digit.parse::<u8>().unwrap()));
    }
    if let Some(digit) = cmd.strip_prefix("/") {
        return Some(Command::Div(digit.parse::<u8>().unwrap()));
    }
    if let &[left, right] = cmd.split("->").collect::<Vec<_>>().as_slice() {
        return Some(Command::Replace(
            left.chars().next().unwrap(),
            right.chars().next().unwrap(),
        ));
    }

    match cmd {
        "oct" => Some(Command::Oct),
        "bksp" => Some(Command::Bksp),
        _ => None,
    }
}

fn generate_command_sequences(
    commands: &[Command],
    len_to_append: usize,
    acc: Vec<Command>,
) -> Vec<Vec<Command>> {
    if len_to_append == 0 {
        vec![acc]
    } else {
        let mut result = Vec::new();
        for (idx, cmd) in commands.iter().enumerate() {
            let mut new_acc = acc.clone();
            new_acc.push(*cmd);

            let mut sequences = generate_command_sequences(commands, len_to_append - 1, new_acc);
            result.append(&mut sequences);
        }

        result
    }
}

fn invoke_command(current_state: &str, cmd: &Command) -> String {
    match cmd {
        Command::Append(digit) => {
            if current_state == "0" {
                digit.to_string()
            } else {
                format!("{current_state}{digit}")
            }
        }
        Command::Mul(digit) => {
            let state_num = current_state
                .parse::<u32>()
                .expect(format!("Unexpected shape of current state: {current_state}").as_str());

            (state_num * (*digit as u32)).to_string()
        }
        Command::Div(digit) => {
            let state_num = current_state
                .parse::<u32>()
                .expect(format!("Unexpected shape of current state: {current_state}").as_str());

            (state_num.div(*digit as u32)).to_string()
        }
        Command::Replace(from, to) => current_state.replace(*from, (*to).to_string().as_str()),
        Command::Oct => {
            let state_num = current_state
                .parse::<u32>()
                .expect(format!("Unexpected shape of current state: {current_state}").as_str());

            format!("{state_num:o}")
        }
        Command::Bksp => {
            if current_state.len() <= 1 {
                "0".to_owned()
            } else {
                current_state[0..(current_state.len() - 1)].to_owned()
            }
        }
    }
}

fn traverse_commands(cmds: &[Command]) -> HashSet<String> {
    let mut result = HashSet::new();
    result.insert("0".to_owned());

    let mut current_states: Vec<String> = vec!["0".to_owned()];
    loop {
        current_states = cmds
            .iter()
            .flat_map(|cmd| {
                current_states
                    .iter()
                    .map(|state| invoke_command(state, cmd))
            })
            .filter(|state| state.len() <= 4)
            .filter(|it| !result.contains(it))
            .collect();

        if current_states.is_empty() {
            break;
        }

        for s in &current_states {
            result.insert(s.clone());
        }
    }

    result
}
