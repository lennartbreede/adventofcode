use std::io;
use std::time::Instant;

fn get_rank(c: char) -> usize {
    match c {
        'r' => 6,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!("impossible char {c:?}"),
    }
}

fn get_distance(position: usize, target_rank: usize) -> usize {
    let d = target_rank as i8 - (position % 6) as i8;
    (if d <= 0 { d + 6 } else { d }) as usize
}

fn walk(ranks: impl IntoIterator<Item = usize>) -> usize {
    ranks
        .into_iter()
        .fold(0, |position, rank| position + get_distance(position, rank))
}

fn part1(input: &str) -> usize {
    walk(input.trim_end().chars().map(get_rank))
}

fn part2(input: &str) -> usize {
    let mut ranks: Vec<_> = input.trim_end().chars().map(get_rank).collect();
    ranks.sort_unstable();
    walk(ranks.into_iter().rev())
}

fn main() -> io::Result<()> {
    let input = aoc_2026::read_input(2)?;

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

    #[test]
    fn test_part1() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
