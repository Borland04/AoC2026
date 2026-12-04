use crate::util::read_input;

static COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
static ANY_COLOR: char = '?';

pub fn solve_1() -> String {
    let input = read_input(4, false);
    let result: usize = input.iter().map(|barcode| solve_barcode(barcode)).sum();

    result.to_string()
}

pub fn solve_2() -> String {
    let input = read_input(4, false);
    let barcode = input.join("");

    solve_barcode(&barcode).to_string()
}

fn solve_barcode(barcode: &str) -> usize {
    let barcode_chars: Vec<char> = barcode.chars().collect();
    for l in 1..barcode.len() {
        let initial_program = barcode[0..l].chars().collect::<Vec<_>>();
        let result = find_program_placeholder_colors(&initial_program, &barcode_chars);

        if let Some(program) = result {
            println!("{barcode} - {program:?}");
            return program.len();
        }
    }

    println!("{barcode} - {barcode:?}");
    barcode.len()
}

fn find_program_placeholder_colors(
    program_with_placeholders: &[char],
    barcode: &[char],
) -> Option<Vec<char>> {
    for i in 0..program_with_placeholders.len() {
        if program_with_placeholders[i] == ANY_COLOR {
            // Early-exit check in case program is not possible at all
            // (excluding 1-symbol program, cause there's no prefix for it =D)
            if i > 0 {
                let program_prefix = &program_with_placeholders[0..i];
                if !is_program_possible(program_prefix, program_with_placeholders.len(), barcode) {
                    return None;
                }
            }

            let result = COLORS
                .iter()
                .flat_map(|c| {
                    let mut new_program = program_with_placeholders.to_owned();
                    new_program[i] = *c;
                    find_program_placeholder_colors(&new_program, barcode)
                })
                .next();

            return result;
        }
    }

    println!("Checking program {program_with_placeholders:?}");
    // If program reached this, it means "no placeholders in a program"
    // Just verify it is compatible with a barcode
    if verify_program(program_with_placeholders, barcode) {
        Some(program_with_placeholders.to_owned())
    } else {
        None
    }
}

fn verify_program(program: &[char], barcode: &[char]) -> bool {
    let program_len = program.len();

    barcode.iter().enumerate().all(|(bi, bc)| {
        if *bc == ANY_COLOR {
            true
        } else {
            let program_idx = bi % program_len;
            *bc == program[program_idx]
        }
    })
}

fn is_program_possible(program_prefix: &[char], program_len: usize, barcode: &[char]) -> bool {
    let mut offset: usize = 0;
    'outer: loop {
        for i in 0..program_prefix.len() {
            if offset + i >= barcode.len() {
                break 'outer;
            }

            let bc = barcode[offset + i];
            if bc != ANY_COLOR && bc != program_prefix[i] {
                return false;
            }
        }

        offset += program_len;
    }

    true
}
