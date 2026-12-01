use std::{cmp::Reverse, collections::HashMap};

use aoclib::{ParseLine, Runner, output, read_lines};

#[derive(Default)]
pub struct Aoc2026_01 {
    /// Distinct IDs, most common first.
    ids_by_count: Vec<u64>,
}

impl Aoc2026_01 {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Distinct IDs ordered from most to least common.
fn ids_by_count(ids: &[u64]) -> Vec<u64> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for id in ids {
        *counts.entry(*id).or_default() += 1;
    }

    let mut by_count: Vec<(u64, usize)> = counts.into_iter().collect();
    by_count.sort_by_key(|&(_, count)| Reverse(count));

    by_count.into_iter().map(|(id, _)| id).collect()
}

fn product_of_most_common3(ids_by_count: &[u64]) -> u64 {
    ids_by_count.iter().take(3).product()
}

fn product_of_least_common3(ids_by_count: &[u64]) -> u64 {
    ids_by_count.iter().rev().take(3).product()
}

impl Runner for Aoc2026_01 {
    fn name(&self) -> (usize, usize) {
        (2026, 1)
    }

    fn parse(&mut self) {
        let (year, day) = self.name();
        let ids: Vec<u64> = read_lines(format!("inputs/{year}_{day}.txt")).parse_lines();
        self.ids_by_count = ids_by_count(&ids);
    }

    fn part1(&mut self) -> Vec<String> {
        output(product_of_most_common3(&self.ids_by_count))
    }

    fn part2(&mut self) -> Vec<String> {
        output(product_of_least_common3(&self.ids_by_count))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: [u64; 21] = [
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ];

    #[test]
    fn multiplies_three_most_common_ids_in_example() {
        let sorted = ids_by_count(&EXAMPLE);

        assert_eq!(product_of_most_common3(&sorted), 186276);
    }

    #[test]
    fn multiplies_three_least_common_ids_in_example() {
        let sorted = ids_by_count(&EXAMPLE);

        assert_eq!(product_of_least_common3(&sorted), 193050);
    }
}
