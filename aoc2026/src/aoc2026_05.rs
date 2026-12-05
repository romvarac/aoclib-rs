use std::collections::HashSet;

use aoclib::{Runner, output, read_lines};

const MAX_PRESSES: usize = 3;
/// Part 2's screen shows at most four digits.
const MAX_DISPLAY: u128 = 9999;

#[derive(Debug, Clone, PartialEq)]
enum Button {
    Append(String),
    Multiply(u128),
    Divide(u128),
    Replace(String, String),
    Oct,
    Backspace,
}

#[derive(Default)]
pub struct Aoc2026_05 {
    buttons: Vec<Button>,
}

impl Aoc2026_05 {
    pub fn new() -> Self {
        Self::default()
    }
}

fn parse_number(text: &str) -> u128 {
    text.parse()
        .unwrap_or_else(|err| panic!("invalid number {text:?}: {err}"))
}

fn parse_digits(text: &str) -> String {
    assert!(
        !text.is_empty() && text.chars().all(|ch| ch.is_ascii_digit()),
        "invalid digits {text:?}"
    );
    text.to_string()
}

fn parse_button(label: &str) -> Button {
    if label == "oct" {
        Button::Oct
    } else if label == "bksp" {
        Button::Backspace
    } else if let Some(factor) = label.strip_prefix('*') {
        Button::Multiply(parse_number(factor))
    } else if let Some(divisor) = label.strip_prefix('/') {
        let divisor = parse_number(divisor);
        assert!(divisor != 0, "button [/0] divides by zero");
        Button::Divide(divisor)
    } else if let Some((from, to)) = label.split_once("->") {
        Button::Replace(parse_digits(from), parse_digits(to))
    } else {
        Button::Append(parse_digits(label))
    }
}

/// Reads every `[...]` button label, whatever whitespace or lines separate them.
fn parse_buttons<S: AsRef<str>>(lines: &[S]) -> Vec<Button> {
    let text: String = lines
        .iter()
        .map(|line| line.as_ref())
        .collect::<Vec<_>>()
        .join(" ");
    text.split('[')
        .skip(1)
        .map(|chunk| {
            let (label, _) = chunk
                .split_once(']')
                .unwrap_or_else(|| panic!("unclosed button label in {chunk:?}"));
            parse_button(label.trim())
        })
        .collect()
}

/// Reads decimal digits as a number; leading zeros (e.g. after `[1->0]`) vanish.
fn from_digits(digits: &str) -> u128 {
    if digits.is_empty() {
        return 0;
    }
    digits
        .parse()
        .unwrap_or_else(|_| panic!("display value {digits} overflows u128"))
}

fn press(value: u128, button: &Button) -> u128 {
    let overflow = || panic!("pressing {button:?} on {value} overflows u128");
    match button {
        Button::Append(digits) if value == 0 => from_digits(digits),
        Button::Append(digits) => from_digits(&format!("{value}{digits}")),
        Button::Multiply(factor) => value.checked_mul(*factor).unwrap_or_else(overflow),
        Button::Divide(divisor) => value / divisor,
        Button::Replace(from, to) => from_digits(&value.to_string().replace(from, to)),
        Button::Oct => from_digits(&format!("{value:o}")),
        Button::Backspace => value / 10,
    }
}

/// A press that would push the value past four digits does nothing.
fn press_on_display(value: u128, button: &Button) -> u128 {
    let next = press(value, button);
    if next > MAX_DISPLAY { value } else { next }
}

/// Every value reachable from 0 in at most `max_presses`, stopping early once
/// no press yields anything new.
fn reachable(
    buttons: &[Button],
    max_presses: usize,
    step: fn(u128, &Button) -> u128,
) -> HashSet<u128> {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];
    for _ in 0..max_presses {
        if frontier.is_empty() {
            break;
        }
        frontier = frontier
            .iter()
            .flat_map(|&value| buttons.iter().map(move |button| step(value, button)))
            .filter(|&value| seen.insert(value))
            .collect();
    }
    seen
}

fn sum(values: HashSet<u128>) -> u128 {
    values
        .into_iter()
        .try_fold(0u128, u128::checked_add)
        .expect("sum of reachable values overflows u128")
}

fn sum_reachable(buttons: &[Button]) -> u128 {
    sum(reachable(buttons, MAX_PRESSES, press))
}

/// With the four-digit cap the state space is finite, so the search runs
/// until the frontier is empty.
fn sum_reachable_on_display(buttons: &[Button]) -> u128 {
    sum(reachable(buttons, usize::MAX, press_on_display))
}

impl Runner for Aoc2026_05 {
    fn name(&self) -> (usize, usize) {
        (2026, 5)
    }

    fn parse(&mut self) {
        let (year, day) = self.name();
        self.buttons = parse_buttons(&read_lines(format!("inputs/{year}_{day}.txt")));
    }

    fn part1(&mut self) -> Vec<String> {
        output(sum_reachable(&self.buttons))
    }

    fn part2(&mut self) -> Vec<String> {
        output(sum_reachable_on_display(&self.buttons))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn parses_every_button_kind() {
        assert_eq!(
            parse_buttons(&[EXAMPLE]),
            vec![
                Button::Append("9".into()),
                Button::Multiply(9),
                Button::Divide(2),
                Button::Replace("1".into(), "9".into()),
                Button::Oct,
                Button::Backspace,
            ]
        );
    }

    #[test]
    fn presses_follow_the_described_examples() {
        assert_eq!(press(0, &Button::Append("3".into())), 3);
        assert_eq!(press(3, &Button::Append("3".into())), 33);
        assert_eq!(press(0, &Button::Multiply(11)), 0);
        assert_eq!(press(123, &Button::Multiply(11)), 1353);
        assert_eq!(press(118, &Button::Divide(7)), 16);
        assert_eq!(press(16, &Button::Divide(7)), 2);
        assert_eq!(press(101, &Button::Replace("1".into(), "8".into())), 808);
        assert_eq!(press(0, &Button::Replace("0".into(), "8".into())), 8);
        assert_eq!(press(123, &Button::Oct), 173);
        assert_eq!(press(173, &Button::Oct), 255);
        assert_eq!(press(26, &Button::Backspace), 2);
        assert_eq!(press(2, &Button::Backspace), 0);
        assert_eq!(press(0, &Button::Backspace), 0);
    }

    #[test]
    fn reaches_the_22_example_numbers_in_three_presses() {
        let mut values: Vec<u128> = reachable(&parse_buttons(&[EXAMPLE]), 3, press)
            .into_iter()
            .collect();
        values.sort();
        assert_eq!(
            values,
            vec![
                0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891,
                999
            ]
        );
    }

    #[test]
    fn sums_example_reachable_numbers_to_4268() {
        assert_eq!(sum_reachable(&parse_buttons(&[EXAMPLE])), 4268);
    }

    #[test]
    fn ignores_presses_that_exceed_four_digits() {
        assert_eq!(press_on_display(4096, &Button::Multiply(2)), 8192);
        assert_eq!(press_on_display(8192, &Button::Multiply(2)), 8192);
    }

    #[test]
    fn sums_example_numbers_reachable_on_four_digit_display_to_35332647() {
        assert_eq!(
            sum_reachable_on_display(&parse_buttons(&[EXAMPLE])),
            35332647
        );
    }
}
