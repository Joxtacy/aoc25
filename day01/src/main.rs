use itertools::Itertools;
use utils::parse_lines;

const INPUT: &str = include_str!("../../inputs/day01.txt");

///
/// Answer = 1036
///
fn part1(input: &str) -> i32 {
    let data = parse_lines(input);
    let mut current_position = 50;
    let mut number_of_zeros = 0;

    for line in data {
        let operation = line
            .get(..1)
            .expect("Each line should have an operation. (L,R)");
        let number = line
            .get(1..)
            .expect("Each line should have a number following the operation");
        let number = number.parse::<i32>().expect("Number should be an i32");

        match operation {
            "L" => current_position -= number % 100,
            "R" => current_position += number % 100,
            _ => panic!("There should only be two types of operations, L or R"),
        }

        if current_position > 99 {
            current_position -= 100;
        } else if current_position < 0 {
            current_position += 100;
        }

        if current_position == 0 {
            number_of_zeros += 1;
        }
    }
    number_of_zeros
}

///
/// Answer = 6228
///
fn part2(input: &str) -> i32 {
    let data = parse_lines(input);
    let mut current_position = 50;
    let mut number_of_zeros = 0;

    for line in data {
        let operation = line
            .get(..1)
            .expect("Each line should have an operation. (L,R)");
        let number = line
            .get(1..)
            .expect("Each line should have a number following the operation");
        let number = number.parse::<i32>().expect("Number should be an i32");

        match operation {
            "L" => {
                for _ in 0..number {
                    current_position -= 1;
                    if current_position == 0 {
                        number_of_zeros += 1;
                    } else if current_position < 0 {
                        current_position += 100;
                    }
                }
            }
            "R" => {
                for _ in 0..number {
                    current_position += 1;
                    if current_position == 100 {
                        current_position -= 100;
                    }

                    if current_position == 0 {
                        number_of_zeros += 1;
                    }
                }
            }
            _ => panic!("There should only be two types of operations, L or R"),
        }
    }
    number_of_zeros
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 3);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 6);
    }
}
