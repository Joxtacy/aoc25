use std::{ops::RangeInclusive, str::from_utf8};

use itertools::Itertools;
use nom::{
    IResult, Parser, bytes::tag, character::digit1, combinator::map_res, multi::separated_list1,
    sequence::separated_pair,
};

const INPUT: &str = include_str!("../../inputs/day02.txt");

#[derive(Debug, PartialEq)]
struct NumberPair(u64, u64);

/// Parse a single number
fn parse_number(input: &str) -> IResult<&str, u64> {
    map_res(digit1(), |s: &str| s.parse::<u64>()).parse(input)
}

/// Parse a pair like "23340-2983429"
fn parse_pair(input: &str) -> IResult<&str, RangeInclusive<u64>> {
    separated_pair(parse_number, tag("-"), parse_number)
        .map(|(first, second)| RangeInclusive::new(first, second))
        .parse(input)
}

/// Parse multiple pairs separated by commas
fn parse_pairs(input: &str) -> IResult<&str, Vec<RangeInclusive<u64>>> {
    separated_list1(tag(","), parse_pair).parse(input)
}

/// Parse multiple pairs separated by commas
fn parse_pairs_simple(input: &str) -> IResult<&str, Vec<(u64, u64)>> {
    separated_list1(
        tag(","),
        separated_pair(
            map_res(digit1(), |s: &str| s.parse::<u64>()),
            tag("-"),
            map_res(digit1(), |s: &str| s.parse::<u64>()),
        ),
    )
    .parse(input)
}

///
/// Answer = 44487518055
///
fn part1(input: &str) -> u64 {
    let mut sum = 0;
    match parse_pairs_simple(input) {
        Ok((_, pairs)) => {
            for (first_id, last_id) in pairs {
                for i in first_id..=last_id {
                    if has_repeating_halves(i) {
                        sum += i;
                    }
                }
            }
        }
        Err(error) => {
            eprintln!("Failed to parse input: {}", error)
        }
    }
    sum
}

fn has_repeating_halves(n: u64) -> bool {
    let s = n.to_string();
    let len = s.len();

    if !len.is_multiple_of(2) {
        return false;
    }

    let (first, second) = s.split_at(len / 2);
    first == second
}

///
/// Answer = 53481866137
///
fn part2(input: &str) -> u64 {
    let mut sum = 0;
    match parse_pairs_simple(input) {
        Ok((_, pairs)) => {
            for (first_id, last_id) in pairs {
                for i in first_id..=last_id {
                    let s = i.to_string();
                    for j in 2..=s.len() {
                        if s.len() % j == 0 {
                            let chunk_size = s.len() / j;
                            let chunks = s
                                .as_bytes()
                                .chunks(chunk_size)
                                .map(|chunk| from_utf8(chunk).unwrap())
                                .map(|chunk| chunk.parse::<u64>().unwrap())
                                .collect::<Vec<_>>();

                            let d = chunks[0];
                            let mut all_equal = true;
                            for k in chunks.iter().skip(1) {
                                if d != *k {
                                    all_equal = false;
                                    break;
                                }
                            }
                            if all_equal {
                                sum += i;
                                break;
                            }
                        }
                    }
                }
            }
        }
        Err(error) => {
            eprintln!("Failed to parse input: {}", error)
        }
    }
    sum
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const EXAMPLE: &str = indoc! { "
11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124
"
    };

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 1227775554);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 4174379265);
    }
}
