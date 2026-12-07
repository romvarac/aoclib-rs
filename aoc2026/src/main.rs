use aoclib::{Runner, Selector, run_solution};

mod aoc2026_01;
mod aoc2026_02;
mod aoc2026_03;
mod aoc2026_04;
mod aoc2026_05;
mod aoc2026_06;

use aoc2026_01::*;
use aoc2026_02::*;
use aoc2026_03::*;
use aoc2026_04::*;
use aoc2026_05::*;
use aoc2026_06::*;

fn main() {
    run_2026(Selector::Last);
}

fn run_2026(which: Selector) {
    let mut day01 = Aoc2026_01::new();
    let mut day02 = Aoc2026_02::new();
    let mut day03 = Aoc2026_03::new();
    let mut day04 = Aoc2026_04::new();
    let mut day05 = Aoc2026_05::new();
    let mut day06 = Aoc2026_06::new();

    let mut days: Vec<&mut dyn Runner> = vec![&mut day01, &mut day02, &mut day03, &mut day04, &mut day05, &mut day06];
    match which {
        Selector::All => {
            for d in days {
                run_solution(d);
            }
        }
        Selector::Last => {
            let last = days.len() - 1;
            let d = &mut days[last];
            run_solution(*d);
        }
        Selector::One(num) => {
            let d = &mut days[num - 1];
            run_solution(*d);
        }
    }
}
