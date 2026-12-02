use aoclib::{Runner, output, read_single_line};

/// Waypoint colors in the order they repeat along the path.
const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

#[derive(Default)]
pub struct Aoc2026_02 {
    /// The program as color indices into `COLORS`.
    program: Vec<usize>,
}

impl Aoc2026_02 {
    pub fn new() -> Self {
        Self::default()
    }
}

fn parse_program(chars: &[char]) -> Vec<usize> {
    chars
        .iter()
        .filter(|ch| !ch.is_whitespace())
        .map(|ch| {
            COLORS
                .iter()
                .position(|color| color == ch)
                .unwrap_or_else(|| panic!("unknown waypoint color {ch:?}"))
        })
        .collect()
}

/// Total distance traveled, starting on a red waypoint.
///
/// Only the current color matters, since the path repeats every
/// `COLORS.len()` waypoints. "Next" waypoint of the current color is a full
/// cycle away, so each step travels 1..=6, never 0.
fn travel_distance(program: &[usize]) -> u64 {
    let cycle = COLORS.len();
    let mut current = 0;
    let mut total = 0;
    for &target in program {
        total += ((target + cycle - current - 1) % cycle + 1) as u64;
        current = target;
    }
    total
}

/// Distance traveled when the program is reordered so every move is as long
/// as possible: at each step, use the remaining color that is furthest ahead.
fn max_travel_distance(program: &[usize]) -> u64 {
    let cycle = COLORS.len();
    let mut remaining = [0usize; COLORS.len()];
    for &color in program {
        remaining[color] += 1;
    }

    let mut current = 0;
    let mut total = 0;
    for _ in program {
        // Same color is a full cycle away, one color behind is cycle - 1, ...
        let (back, target) = (0..cycle)
            .map(|back| (back, (current + cycle - back) % cycle))
            .find(|&(_, color)| remaining[color] > 0)
            .expect("a color remains while steps remain");
        remaining[target] -= 1;
        total += (cycle - back) as u64;
        current = target;
    }
    total
}

impl Runner for Aoc2026_02 {
    fn name(&self) -> (usize, usize) {
        (2026, 2)
    }

    fn parse(&mut self) {
        let (year, day) = self.name();
        self.program = parse_program(&read_single_line(format!("inputs/{year}_{day}.txt")));
    }

    fn part1(&mut self) -> Vec<String> {
        output(travel_distance(&self.program))
    }

    fn part2(&mut self) -> Vec<String> {
        output(max_travel_distance(&self.program))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn distance_for(program: &str) -> u64 {
        let chars: Vec<char> = program.chars().collect();
        travel_distance(&parse_program(&chars))
    }

    #[test]
    fn travels_16_for_walkthrough_example() {
        assert_eq!(distance_for("obbvb"), 16);
    }

    #[test]
    fn travels_full_cycle_when_target_is_current_color() {
        assert_eq!(distance_for("roygbv"), 11);
        assert_eq!(distance_for("vvvvvv"), 35);
    }

    #[test]
    fn travels_5_when_target_is_one_color_behind() {
        assert_eq!(distance_for("vbgyor"), 30);
    }

    fn max_distance_for(program: &str) -> u64 {
        let chars: Vec<char> = program.chars().collect();
        max_travel_distance(&parse_program(&chars))
    }

    #[test]
    fn rearranged_program_travels_32_for_walkthrough_example() {
        assert_eq!(max_distance_for("rybryb"), 32);
    }

    #[test]
    fn rearranged_program_matches_other_examples() {
        assert_eq!(max_distance_for("vrvbvg"), 33);
        assert_eq!(max_distance_for("groovyyoyo"), 55);
        assert_eq!(max_distance_for("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn ignores_trailing_newline() {
        assert_eq!(distance_for("obbvb\n"), 16);
    }
}
