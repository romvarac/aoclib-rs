use aoclib::{Runner, output, read_lines};

#[derive(Default)]
pub struct Aoc2026_03 {
    /// `trees[row][col]` is true where the map has a tree.
    trees: Vec<Vec<bool>>,
}

impl Aoc2026_03 {
    pub fn new() -> Self {
        Self::default()
    }
}

fn parse_map<S: AsRef<str>>(lines: &[S]) -> Vec<Vec<bool>> {
    lines
        .iter()
        .map(|line| line.as_ref().trim())
        .filter(|line| !line.is_empty())
        .map(|line| {
            line.chars()
                .map(|ch| match ch {
                    '#' => true,
                    '.' => false,
                    _ => panic!("unknown map cell {ch:?}"),
                })
                .collect()
        })
        .collect()
}

/// Counts grid-aligned squares with a tree at all four corners.
///
/// Each square is found exactly once from its top edge: two trees in the same
/// row `side` apart, plus trees `side` rows below both of them.
fn count_squares(trees: &[Vec<bool>]) -> u64 {
    let has_tree = |row: usize, col: usize| {
        trees
            .get(row)
            .and_then(|cells| cells.get(col))
            .copied()
            .unwrap_or(false)
    };

    let mut count = 0;
    for (row, cells) in trees.iter().enumerate() {
        let cols: Vec<usize> = (0..cells.len()).filter(|&col| cells[col]).collect();
        for (i, &left) in cols.iter().enumerate() {
            for &right in &cols[i + 1..] {
                let bottom = row + (right - left);
                if has_tree(bottom, left) && has_tree(bottom, right) {
                    count += 1;
                }
            }
        }
    }
    count
}

/// Counts squares at any rotation with a tree at all four corners.
///
/// Walking a square's corners in order, the four edge vectors are one vector
/// rotated by 0, 90, 180 and 270 degrees, and exactly one of them points into
/// the quadrant `drow >= 0, dcol > 0`. Taking only that edge as the starting
/// edge counts each square exactly once.
fn count_rotated_squares(trees: &[Vec<bool>]) -> u64 {
    let has_tree = |(row, col): (i64, i64)| {
        usize::try_from(row)
            .ok()
            .zip(usize::try_from(col).ok())
            .and_then(|(row, col)| trees.get(row)?.get(col).copied())
            .unwrap_or(false)
    };

    let positions: Vec<(i64, i64)> = trees
        .iter()
        .enumerate()
        .flat_map(|(row, cells)| {
            cells
                .iter()
                .enumerate()
                .filter(|&(_, &is_tree)| is_tree)
                .map(move |(col, _)| (row as i64, col as i64))
        })
        .collect();

    let mut count = 0;
    for &(row, col) in &positions {
        for &(next_row, next_col) in &positions {
            let (drow, dcol) = (next_row - row, next_col - col);
            if drow < 0 || dcol <= 0 {
                continue;
            }
            // The edge turned 90 degrees leads to the other two corners.
            if has_tree((next_row - dcol, next_col + drow)) && has_tree((row - dcol, col + drow)) {
                count += 1;
            }
        }
    }
    count
}

impl Runner for Aoc2026_03 {
    fn name(&self) -> (usize, usize) {
        (2026, 3)
    }

    fn parse(&mut self) {
        let (year, day) = self.name();
        self.trees = parse_map(&read_lines(format!("inputs/{year}_{day}.txt")));
    }

    fn part1(&mut self) -> Vec<String> {
        output(count_squares(&self.trees))
    }

    fn part2(&mut self) -> Vec<String> {
        output(count_rotated_squares(&self.trees))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn squares_in(map: &[&str]) -> u64 {
        count_squares(&parse_map(map))
    }

    #[test]
    fn counts_one_square_in_each_single_square_example() {
        assert_eq!(
            squares_in(&["#...#", ".....", ".....", ".....", "#...#"]),
            1
        );
        assert_eq!(
            squares_in(&[".#..#", ".....", ".....", ".#..#", "....."]),
            1
        );
        assert_eq!(
            squares_in(&[".....", ".....", ".##..", ".##..", "....."]),
            1
        );
        assert_eq!(
            squares_in(&["#.###", ".##.#", "##.##", ".#.#.", ".##.#"]),
            1
        );
    }

    #[test]
    fn counts_two_squares_in_each_double_square_example() {
        assert_eq!(squares_in(&["#..#", ".##.", ".##.", "#..#"]), 2);
        assert_eq!(
            squares_in(&["#...#", ".....", "..#.#", ".....", "#.#.#"]),
            2
        );
        assert_eq!(
            squares_in(&[
                "#...#..", ".......", "..#...#", ".......", "#...#..", ".......", "..#...#",
            ]),
            2
        );
        assert_eq!(
            squares_in(&[".##..", ".##.#", ".....", "#.##.", "..##."]),
            2
        );
    }

    #[test]
    fn counts_small_and_large_squares_in_lattice() {
        assert_eq!(
            squares_in(&["#.#.#", ".....", "#.#.#", ".....", "#.#.#"]),
            5
        );
    }

    #[test]
    fn counts_30_squares_in_full_5x5_grid() {
        assert_eq!(squares_in(&["#####"; 5]), 30);
    }

    fn rotated_squares_in(map: &[&str]) -> u64 {
        count_rotated_squares(&parse_map(map))
    }

    #[test]
    fn counts_one_rotated_square_in_each_single_square_example() {
        assert_eq!(
            rotated_squares_in(&["#...#", ".....", ".....", ".....", "#...#"]),
            1
        );
        assert_eq!(
            rotated_squares_in(&[".#...", "....#", ".....", "#....", "...#."]),
            1
        );
        assert_eq!(
            rotated_squares_in(&["..#..", ".....", "#...#", ".....", "..#.."]),
            1
        );
        assert_eq!(
            rotated_squares_in(&[
                "....#..", ".......", "#......", ".......", "......#", ".......", "..#....",
            ]),
            1
        );
    }

    #[test]
    fn counts_six_rotated_squares_in_each_lattice_example() {
        assert_eq!(
            rotated_squares_in(&[
                "#..#..#", ".......", ".......", "#..#..#", ".......", ".......", "#..#..#",
            ]),
            6
        );
        assert_eq!(
            rotated_squares_in(&[
                "..#....", "....#..", ".#....#", "...#...", "#....#.", "..#....", "....#..",
            ]),
            6
        );
    }

    #[test]
    fn counts_5_rotated_squares_in_irregular_map() {
        assert_eq!(
            rotated_squares_in(&["#.###", ".##.#", "##.##", ".#.#.", ".##.#"]),
            5
        );
    }

    #[test]
    fn counts_196_rotated_squares_in_full_7x7_grid() {
        assert_eq!(rotated_squares_in(&["#######"; 7]), 196);
    }
}
