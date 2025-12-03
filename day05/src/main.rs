use std::ops::RangeInclusive;

const INPUT: &str = include_str!("../../inputs/day05.txt");

///
/// Answer = 896
///
fn part1(input: &str) -> i32 {
    let s = input.split("\n\n").collect::<Vec<_>>();

    let ranges = s[0].trim();
    let ranges = ranges
        .split_whitespace()
        .map(|range| {
            let (a, b) = range.split_once('-').expect("Should be splittable");
            RangeInclusive::new(
                a.parse::<u64>().expect("Should be parseable"),
                b.parse::<u64>().expect("Should be parseable"),
            )
        })
        .collect::<Vec<RangeInclusive<u64>>>();

    let ids = s[1].trim();
    let ids = ids
        .split_whitespace()
        .map(|id| id.parse::<u64>().expect("Should be parseable"))
        .collect::<Vec<u64>>();

    let mut num_fresh_ingredients = 0;
    for id in ids {
        for range in ranges.clone() {
            if range.contains(&id) {
                num_fresh_ingredients += 1;
                break;
            }
        }
    }
    num_fresh_ingredients
}

#[derive(Debug, Clone)]
struct Interval {
    start: u64,
    end: u64,
}

///
/// Answer = 346240317247002
///
fn part2(input: &str) -> u64 {
    let (ranges, _) = input.split_once("\n\n").expect("Should be splittable");
    let intervals = ranges
        .split_whitespace()
        .map(|range| {
            let (a, b) = range.split_once('-').expect("Should be splittable");
            Interval {
                start: a.parse::<u64>().expect("Should be parseable"),
                end: b.parse::<u64>().expect("Should be parseable"),
            }
        })
        .collect::<Vec<Interval>>();

    count_uniques_in_intervals(&intervals)
}

fn count_uniques_in_intervals(intervals: &[Interval]) -> u64 {
    let mut sorted = intervals.to_vec();
    sorted.sort_by_key(|i| i.start);

    let mut total = 0;
    let mut current_start = sorted[0].start;
    let mut current_end = sorted[0].end;

    for interval in sorted.iter().skip(1) {
        if interval.start <= current_end {
            // Merge
            current_end = current_end.max(interval.end);
        } else {
            // Count previous interval and start new one (+1 for inclusive ranges)
            total += current_end - current_start + 1;
            current_start = interval.start;
            current_end = interval.end;
        }
    }

    // Don't forget the last interval (+1 for inclusive ranges)
    total += current_end - current_start + 1;

    total
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "3-5
10-14
16-20
12-18

1
5
8
11
17
32";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 3);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 14);
    }
}
