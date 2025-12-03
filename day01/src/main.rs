use itertools::Itertools;
use nom::{
    IResult, Parser,
    branch::alt,
    character::complete::{char, digit1, line_ending},
    combinator::map_res,
    multi::separated_list1,
};

const INPUT: &str = include_str!("../../inputs/day01.txt");

#[derive(Debug, PartialEq)]
enum Direction {
    Left,
    Right,
}

#[derive(Debug, PartialEq)]
struct Move {
    direction: Direction,
    distance: i32,
}

// Parse a single move like "L30" or "R48"
fn parse_move(input: &str) -> IResult<&str, Move> {
    let (input, direction) = alt((
        char('L').map(|_| Direction::Left),
        char('R').map(|_| Direction::Right),
    ))
    .parse(input)?;

    let (input, distance) = map_res(digit1, |s: &str| s.parse::<i32>()).parse(input)?;

    Ok((
        input,
        Move {
            direction,
            distance,
        },
    ))
}

// Parse the entire input (multiple lines)
fn parse_moves(input: &str) -> IResult<&str, Vec<Move>> {
    separated_list1(line_ending, parse_move).parse(input)
}

///
/// Answer = 1036
///
fn part1(input: &str) -> i32 {
    let mut current_position = 50;
    let mut number_of_zeros = 0;

    match parse_moves(input) {
        Ok((_, moves)) => {
            for m in moves {
                match m {
                    Move {
                        direction: Direction::Left,
                        distance,
                    } => {
                        current_position -= distance % 100;
                    }
                    Move {
                        direction: Direction::Right,
                        distance,
                    } => {
                        current_position += distance % 100;
                    }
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
        }
        Err(error) => {
            eprintln!("Failed to parse input: {}", error);
        }
    }
    number_of_zeros
}

///
/// Answer = 6228
///
fn part2(input: &str) -> i32 {
    let mut current_position = 50;
    let mut number_of_zeros = 0;

    match parse_moves(input) {
        Ok((_, moves)) => {
            for m in moves {
                match m {
                    Move {
                        direction: Direction::Left,
                        distance,
                    } => {
                        for _ in 0..distance {
                            current_position -= 1;
                            if current_position == 0 {
                                number_of_zeros += 1;
                            } else if current_position < 0 {
                                current_position += 100;
                            }
                        }
                    }
                    Move {
                        direction: Direction::Right,
                        distance,
                    } => {
                        for _ in 0..distance {
                            current_position += 1;
                            if current_position == 100 {
                                current_position -= 100;
                            }

                            if current_position == 0 {
                                number_of_zeros += 1;
                            }
                        }
                    }
                }
            }
        }
        Err(error) => {
            eprintln!("Failed to parse input: {}", error);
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
