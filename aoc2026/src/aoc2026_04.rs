use aoclib::{Runner, output, read_lines};

#[derive(Default)]
pub struct Aoc2026_04 {
    /// Each barcode's colors, with `None` where the color is illegible (`?`).
    barcodes: Vec<Vec<Option<char>>>,
}

impl Aoc2026_04 {
    pub fn new() -> Self {
        Self::default()
    }
}

fn parse_barcodes<S: AsRef<str>>(lines: &[S]) -> Vec<Vec<Option<char>>> {
    lines
        .iter()
        .map(|line| line.as_ref().trim())
        .filter(|line| !line.is_empty())
        .map(|line| {
            line.chars()
                .map(|ch| match ch {
                    '?' => None,
                    'r' | 'o' | 'y' | 'g' | 'b' | 'v' => Some(ch),
                    _ => panic!("unknown barcode color {ch:?}"),
                })
                .collect()
        })
        .collect()
}

/// Returns true if repeating some `period`-long instruction list can match
/// every known color: all known colors in the same residue class must agree.
fn fits_period(barcode: &[Option<char>], period: usize) -> bool {
    let mut instructions = vec![None; period];
    for (i, &color) in barcode.iter().enumerate() {
        let Some(color) = color else { continue };
        match instructions[i % period] {
            None => instructions[i % period] = Some(color),
            Some(existing) if existing != color => return false,
            Some(_) => {}
        }
    }
    true
}

/// Fewest instructions that reprint the barcode; at least one is always needed.
fn min_instructions(barcode: &[Option<char>]) -> usize {
    (1..=barcode.len())
        .find(|&period| fits_period(barcode, period))
        .unwrap_or(1)
}

impl Runner for Aoc2026_04 {
    fn name(&self) -> (usize, usize) {
        (2026, 4)
    }

    fn parse(&mut self) {
        let (year, day) = self.name();
        self.barcodes = parse_barcodes(&read_lines(format!("inputs/{year}_{day}.txt")));
    }

    fn part1(&mut self) -> Vec<String> {
        output(
            self.barcodes
                .iter()
                .map(|barcode| min_instructions(barcode))
                .sum::<usize>(),
        )
    }

    fn part2(&mut self) -> Vec<String> {
        // The whole document is really one barcode split by stray newlines.
        let joined: Vec<Option<char>> = self.barcodes.concat();
        output(min_instructions(&joined))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn instructions_for(line: &str) -> usize {
        min_instructions(&parse_barcodes(&[line])[0])
    }

    #[test]
    fn finds_minimum_instructions_for_each_example_barcode() {
        assert_eq!(instructions_for("rgbrgbrgbr"), 3);
        assert_eq!(instructions_for("?rv"), 2);
        assert_eq!(instructions_for("o??v???y"), 5);
        assert_eq!(instructions_for("??bg?v??"), 4);
        assert_eq!(instructions_for("??b?????"), 1);
        assert_eq!(instructions_for("???"), 1);
    }

    #[test]
    fn totals_16_instructions_for_example_list() {
        let barcodes = parse_barcodes(&[
            "rgbrgbrgbr",
            "?rv",
            "o??v???y",
            "??bg?v??",
            "??b?????",
            "???",
        ]);
        let total: usize = barcodes.iter().map(|b| min_instructions(b)).sum();
        assert_eq!(total, 16);
    }

    #[test]
    fn needs_16_instructions_for_joined_example_document() {
        let document = parse_barcodes(&[
            "rro??", "?g", "?g???", "??r?????", "??g?", "??", "yy?v?o", "???v", "b?g??",
            "?y??v?or", "????r?o", "??", "?????", "?r??v?r",
        ]);
        assert_eq!(min_instructions(&document.concat()), 16);
    }
}
