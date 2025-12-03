use itertools::Itertools;

/// Parse input into lines
pub fn parse_lines(input: &str) -> Vec<&str> {
    input.lines().collect_vec()
}

/// Parse input into groups separated by blank lines
pub fn parse_groups(input: &str) -> Vec<Vec<&str>> {
    input
        .split("\n\n")
        .map(|group| group.lines().collect_vec())
        .collect_vec()
}

/// Extract all numbers from a string
pub fn extract_numbers(s: &str) -> Vec<i64> {
    s.split(|c: char| !c.is_numeric() && c != '-')
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse().ok())
        .collect()
}

/// Parse a grid of characters
pub fn parse_grid(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.chars().collect()).collect()
}
