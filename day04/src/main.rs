use itertools::Itertools;
use utils::{Matrix, parse_lines};

const INPUT: &str = include_str!("../../inputs/day04.txt");

///
/// Answer = 1533
///
fn part1(input: &str) -> i32 {
    let lines = parse_lines(input);

    let rows = lines.len();
    let cols = lines[0].len();
    let lines = lines.iter().join("");
    let lines = lines.chars().collect::<Vec<_>>();

    let matrix = Matrix::from_vec(lines, rows, cols).expect("Should become a Matrix");

    let (accessible_toilet_paper_rolls, _) = search_grid(&matrix);
    accessible_toilet_paper_rolls
}

///
/// Answer = 9206
///
fn part2(input: &str) -> i32 {
    let lines = parse_lines(input);

    let rows = lines.len();
    let cols = lines[0].len();
    let lines = lines.iter().join("");
    let lines = lines.chars().collect::<Vec<_>>();

    let mut matrix = Matrix::from_vec(lines, rows, cols).expect("Should become a Matrix");

    let mut total_number_of_accessible_toilet_paper_rolls = 0;

    loop {
        let (accessible_toilet_paper_rolls, list_of_accessible_toilet_paper_roll_coordinates) =
            search_grid(&matrix);
        if accessible_toilet_paper_rolls == 0 {
            break;
        }
        total_number_of_accessible_toilet_paper_rolls += accessible_toilet_paper_rolls;

        for (row, col) in list_of_accessible_toilet_paper_roll_coordinates {
            *matrix.get_mut(row, col).unwrap() = 'X';
        }
    }

    total_number_of_accessible_toilet_paper_rolls
}

fn search_grid(matrix: &Matrix<char>) -> (i32, Vec<(usize, usize)>) {
    let mut accessible_toilet_paper_rolls = 0;
    let mut removable_toilet_paper_rolls = vec![];
    matrix.iter().enumerate().for_each(|(i, v)| {
        let row = i / matrix.cols();
        let col = i % matrix.cols();
        if *v == '@' {
            let t = search_around(row, col, matrix);
            if t < 4 {
                accessible_toilet_paper_rolls += 1;
                removable_toilet_paper_rolls.push((row, col));
            }
        }
    });
    (accessible_toilet_paper_rolls, removable_toilet_paper_rolls)
}

fn search_around(row: usize, col: usize, m: &Matrix<char>) -> u8 {
    let mut toilet_paper_rolls = 0;
    for i in -1..=1 {
        for j in -1..=1 {
            if i == 0 && j == 0 {
                continue;
            }
            let row = row as i32 + i;
            let col = col as i32 + j;
            if row < 0 || col < 0 {
                continue;
            }
            let c = m.get(row as usize, col as usize);
            match c {
                Some(c) if *c == '@' => toilet_paper_rolls += 1,
                _ => continue,
            }
        }
    }
    toilet_paper_rolls
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 13);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 43);
    }
}
