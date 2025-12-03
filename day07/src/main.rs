use itertools::Itertools;
use utils::{Matrix, parse_lines};

const INPUT: &str = include_str!("../../inputs/day07.txt");

///
/// Answer = 1539
///
fn part1(input: &str) -> i32 {
    let lines = parse_lines(input);
    let rows = lines.len();
    let cols = lines[0].len();
    let lines = lines.iter().join("");
    let lines = lines.chars().collect::<Vec<_>>();

    let mut splits = 0;

    let mut matrix = Matrix::from_vec(lines, rows, cols).expect("Should become a Matrix");
    for row in 0..rows {
        for col in 0..cols {
            check_space(&mut matrix, row, col);
        }
    }

    for row in 0..rows {
        for col in 0..cols {
            if did_split(&mut matrix, row, col) {
                splits += 1;
            }
        }
    }

    splits
}

fn did_split(m: &mut Matrix<char>, row: usize, col: usize) -> bool {
    let space = m.get(row, col);
    match space {
        Some(c) if *c == '^' => {
            if let Some(c) = m.get(row - 1, col)
                && *c == '|'
            {
                return true;
            }
        }
        _ => {
            // noop
        }
    }
    false
}

fn check_space(m: &mut Matrix<char>, row: usize, col: usize) {
    let space = m.get(row, col);
    match space {
        Some(c) if *c == 'S' => {
            pew_pew(m, row + 1, col);
        }
        Some(c) if *c == '|' => {
            pew_pew(m, row + 1, col);
        }
        _ => {
            // noop
        }
    }
}

fn pew_pew(m: &mut Matrix<char>, row: usize, col: usize) {
    if let Some(c) = m.get_mut(row, col) {
        if *c == '.' {
            *c = '|';
        } else if *c == '^' {
            pew_pew(m, row, col - 1);
            pew_pew(m, row, col + 1);
        }
    }
}

fn rec(m: &Matrix<char>, row: usize, col: usize, splits: u64) -> u64 {
    let item = m.get(row, col);
    if item.is_none() {
        return splits + 1;
    }

    if let Some(c) = item
        && *c == '.'
    {
        return rec(m, row + 1, col, splits);
    }

    let mut s = splits;
    if let Some(c) = item
        && *c == '^'
    {
        s += rec(m, row + 1, col - 1, splits);
        s += rec(m, row + 1, col + 1, splits);
    }
    s
}

///
/// Answer =
///
fn part2(input: &str) -> u64 {
    let lines = parse_lines(input);
    let rows = lines.len();
    let cols = lines[0].len();
    let lines = lines.iter().join("");
    let lines = lines.chars().collect::<Vec<_>>();
    let start_col = lines.iter().position(|c| *c == 'S').unwrap();

    let matrix = Matrix::from_vec(lines, rows, cols).expect("Should become a Matrix");
    let splits = rec(&matrix, 1, start_col, 0);
    splits as u64
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE: &str = indoc! {"
.......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............
"};

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 21);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 40);
    }
}
