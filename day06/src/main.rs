use nom::{
    IResult, Parser,
    character::complete::{digit1, line_ending, multispace0, one_of, space0, space1},
    combinator::map_res,
    multi::{many0, separated_list1},
    sequence::{pair, preceded, terminated},
};
use utils::parse_lines;

const INPUT: &str = include_str!("../../inputs/day06.txt");

///
/// Answer = 4719804927602
///
fn part1(input: &str) -> u64 {
    let (_, res) = parse_file(input).expect("Should be parseable");
    let (number_lines, symbol_line) = res;

    let res = transpose(number_lines);

    let mut sum = 0;
    for (i, operator) in symbol_line.iter().enumerate() {
        match operator {
            '*' => sum += res[i].iter().fold(1, |acc, e| e * acc),
            '+' => sum += res[i].iter().sum::<u64>(),
            _ => panic!("That shouldn't happen 🙃"),
        }
    }
    sum
}

fn transpose(rows: Vec<Vec<u64>>) -> Vec<Vec<u64>> {
    if rows.is_empty() {
        return vec![];
    }

    let num_cols = rows[0].len();
    let mut columns = vec![Vec::new(); num_cols];

    for row in rows {
        for (i, value) in row.into_iter().enumerate() {
            columns[i].push(value);
        }
    }
    columns
}

fn parse_number_line(input: &str) -> IResult<&str, Vec<u64>> {
    terminated(
        preceded(
            space0,
            separated_list1(space1, map_res(digit1, |s: &str| s.parse::<u64>())),
        ),
        space0,
    )
    .parse(input)
}

fn parse_symbol_line(input: &str) -> IResult<&str, Vec<char>> {
    terminated(
        preceded(space0, separated_list1(space1, one_of("*+"))),
        multispace0,
    )
    .parse(input)
}

fn parse_file(input: &str) -> IResult<&str, (Vec<Vec<u64>>, Vec<char>)> {
    terminated(
        pair(
            many0(terminated(parse_number_line, line_ending)),
            parse_symbol_line,
        ),
        multispace0,
    )
    .parse(input)
}

///
/// Answer =
///
fn part2(input: &str) -> u64 {
    let lines = parse_lines(input);
    0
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
123 328  51 64
 45 64  387 23 
  6 98  215 314
*   +   *   +  "};

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 4277556);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 3263827);
    }
}
