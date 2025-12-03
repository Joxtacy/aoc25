use utils::parse_lines;

const INPUT: &str = include_str!("../../inputs/day03.txt");

fn parse_jolts(input: &str) -> Vec<u8> {
    input
        .split("")
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<u8>())
        .map(|r| r.expect("Battery should have a jolt rating of 1-9"))
        .collect::<Vec<_>>()
}

///
/// Answer = 17158
///
fn part1(input: &str) -> i32 {
    let lines = parse_lines(input);
    let mut sum = 0;
    for line in lines {
        let bank = parse_jolts(line);
        let mut biggest_first_number = bank[0];
        let bank = &bank[1..];
        let mut biggest_second_number = 0;

        for (i, v) in bank.iter().enumerate() {
            if i != bank.len() - 1 && v > &biggest_first_number {
                biggest_first_number = *v;
                biggest_second_number = 0;
            } else if v > &biggest_second_number {
                biggest_second_number = *v;
            }
        }

        let n = format!("{biggest_first_number}{biggest_second_number}")
            .parse::<i32>()
            .expect("Should be a valid number");
        sum += n;
    }
    sum
}

///
/// Answer = 170449335646486
///
fn part2(input: &str) -> u64 {
    let lines = parse_lines(input);
    let mut sum = 0;
    for line in lines {
        let bank = parse_jolts(line);
        // get indexies of the last twelve.
        // then find the biggest available backwards until reaching index before previous item
        let mut indexes = (bank.len() - 12..bank.len()).collect::<Vec<usize>>();

        let mut n = 0;
        let mut ending_index = 0;
        loop {
            if n == 12 {
                break;
            }
            let mut biggest_number_index = indexes[n];
            let mut current_index = indexes[n];
            while current_index > ending_index {
                // do stuff
                // compare number in place starting_index with next to the left
                // if number in left is greater than or equal to number in starting_index replace index
                if bank[current_index - 1] >= bank[biggest_number_index] {
                    biggest_number_index = current_index - 1;
                    indexes[n] = biggest_number_index;
                }
                if current_index - 1 == ending_index {
                    break;
                }
                current_index -= 1;
            }
            ending_index = indexes[n] + 1;
            n += 1;
        }

        let x = indexes.iter().map(|index| bank[*index]).collect::<Vec<_>>();
        let x = x
            .iter()
            .map(|i| i.to_string())
            .collect::<Vec<String>>()
            .join("")
            .parse::<u64>()
            .unwrap();
        sum += x;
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

    const EXAMPLE: &str = "987654321111111
811111111111119
234234234234278
818181911112111";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 357);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 3121910778619);
    }
}
