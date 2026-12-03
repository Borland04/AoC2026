use crate::util::read_input;

static TREE: char = '#';

pub fn solve_1() -> String {
    let input = read_input(3, false)
        .iter()
        .map(|row| row.chars().collect::<Vec<char>>())
        .collect::<Vec<_>>();
    let height = input.len();
    assert!(height > 0, "Map should not be empty!");
    let width = input[0].len();
    assert!(width > 0, "Map should not be empty!");

    let mut result: u32 = 0;
    for h in 0..(height - 1) {
        for w in 0..(width - 1) {
            if input[h][w] == TREE {
                for square_len in 1..=(width - 1 - w) {
                    if is_square(&input, w, h, square_len) {
                        result += 1;
                    }
                }
            }
        }
    }

    result.to_string()
}

pub fn solve_2() -> String {
    let input = read_input(3, false)
        .iter()
        .map(|row| row.chars().collect::<Vec<char>>())
        .collect::<Vec<_>>();
    let height = input.len();
    assert!(height > 0, "Map should not be empty!");
    let width = input[0].len();
    assert!(width > 0, "Map should not be empty!");

    let mut result: u32 = 0;
    for h in 0..(height - 1) {
        for w in 0..(width - 1) {
            if input[h][w] == TREE {
                for h2 in (h + 1)..height {
                    for w2 in 0..=w {
                        if input[h2][w2] == TREE && is_rotated_square(&input, (h, w), (h2, w2)) {
                            result += 1;
                        }
                    }
                }
            }
        }
    }

    result.to_string()
}

fn is_square(map: &[Vec<char>], left: usize, top: usize, square_len: usize) -> bool {
    let fit_in_map = top + square_len < map.len() && left + square_len < map[0].len();

    fit_in_map
        && map[top][left] == TREE
        && map[top][left + square_len] == TREE
        && map[top + square_len][left] == TREE
        && map[top + square_len][left + square_len] == TREE
}

fn is_rotated_square(
    map: &[Vec<char>],
    (ha, wa): (usize, usize),
    (hb, wb): (usize, usize),
) -> bool {
    let (dh, dw) = (hb as i32 - ha as i32, wb as i32 - wa as i32);

    let (hc, wc) = (hb as i32 - dw, wb as i32 + dh);
    let (hd, wd) = (ha as i32 - dw, wa as i32 + dh);

    let map_height = map.len() as i32;
    let map_width = map[0].len() as i32;
    let fit_in_map = hc >= 0
        && hc < map_height
        && hd >= 0
        && hd < map_height
        && wc >= 0
        && wc < map_width
        && wd >= 0
        && wd < map_width;

    fit_in_map && map[hc as usize][wc as usize] == TREE && map[hd as usize][wd as usize] == TREE
}
