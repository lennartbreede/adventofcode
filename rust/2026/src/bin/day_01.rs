use std::collections::HashMap;
use std::io;
use std::time::Instant;

fn sort_input_by_frequency(input: &str) -> Vec<usize> {
    let mut counts = HashMap::new();

    for line in input.lines() {
        let number = line.parse::<usize>().unwrap();
        *counts.entry(number).or_insert(0) += 1;
    }

    let mut ranked: Vec<_> = counts.into_iter().collect();
    ranked.sort_unstable_by_key(|&(_, count)| count);
    ranked.into_iter().map(|(number, _)| number).collect()
}

fn part1(input: &str) -> usize {
    let mut sorted = sort_input_by_frequency(input);
    sorted.iter().rev().take(3).product()
}

fn part2(input: &str) -> usize {
    let sorted = sort_input_by_frequency(input);
    sorted.iter().take(3).product()
}

fn main() -> io::Result<()> {
    let input = aoc_2026::read_input(2026, 1)?;

    let start = Instant::now();
    let result = part1(&input);
    let elapsed = start.elapsed();
    println!("Part 1: {result} ({elapsed:.2?})");

    let start = Instant::now();
    let result = part2(&input);
    let elapsed = start.elapsed();
    println!("Part 2: {result} ({elapsed:.2?})");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT), 186276)
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT), 193050)
    }
}
