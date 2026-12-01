# aoclib-rs

Rust solutions for [Advent of Code](https://adventofcode.com/), plus a small helper library shared across years.

## Layout

```
aoclib-rs/
├── Cargo.toml          # workspace: aoc2025, aoc2026, aoclib
├── aoclib/             # shared helpers (input reading, Runner trait, timing output)
├── aoc2025/
│   ├── inputs/         # puzzle inputs, named <year>_<day>.txt
│   └── src/
│       ├── main.rs     # picks which day(s) to run
│       └── aoc2025_DD.rs
└── aoc2026/            # same structure as aoc2025
```

| Year | Crate | Days |
|------|-------|------|
| 2025 | `aoc2025` | 1–7 |
| 2026 | `aoc2026` | 1 |

## Running

Inputs are read from the relative path `inputs/<year>_<day>.txt`, so run from the year's directory:

```sh
cd aoc2025   # or aoc2026
cargo run --release
```

Choose what runs in the year's `src/main.rs`, e.g. `aoc2025/src/main.rs`:

```rust
fn main() {
    run_2025(Selector::One(7)); // a single day
    // run_2025(Selector::Last); // the most recent day
    // run_2025(Selector::All);  // every day
}
```

Output shows the parse time and each part's answer with its time (seconds.milliseconds):

```
---2025, Day 7 ---
  0.001 Parsing
  0.000 Part 1: ...
  0.000 Part 2: ...
```

## aoclib

| Item | Purpose |
|------|---------|
| `Runner` trait | `name() -> (year, day)`, `parse()`, `part1()`, `part2()` |
| `run_solution(&mut impl Runner)` | Parses, runs both parts, prints timed results |
| `Selector` | `All`, `One(day)`, `Last` |
| `output(value)` | Wraps any `Display` value as a part's answer (`Vec<String>`) |
| `read_lines(path)` | Non-empty lines as `Vec<String>` |
| `read_to_chars(path)` | Whole file as `Vec<char>` |
| `read_single_line(path)` | File as `Vec<char>`, newlines removed |
| `ParseLine::parse_lines()` | Parses each line of a `Vec<String>` via `FromStr` |

A part returns `Vec<String>` so it can print multi-line answers (e.g. ASCII-art grids); extra lines are indented under the first.

## Adding a day

Shown for 2025; for 2026 swap `2025` → `2026` in paths and names.

1. Save the input as `aoc2025/inputs/2025_<day>.txt`.
2. Create `aoc2025/src/aoc2025_<DD>.rs`:

   ```rust
   use aoclib::{Runner, output, read_lines};

   #[derive(Default)]
   pub struct Aoc2025_08 {
       lines: Vec<String>,
   }

   impl Aoc2025_08 {
       pub fn new() -> Self {
           Self::default()
       }
   }

   impl Runner for Aoc2025_08 {
       fn name(&self) -> (usize, usize) {
           (2025, 8)
       }

       fn parse(&mut self) {
           let (year, day) = self.name();
           self.lines = read_lines(format!("inputs/{year}_{day}.txt"));
       }

       fn part1(&mut self) -> Vec<String> {
           output("unsolved")
       }

       fn part2(&mut self) -> Vec<String> {
           output("unsolved")
       }
   }
   ```

3. In `main.rs`, add `mod aoc2025_08;` and `use aoc2025_08::*;`, create the day in `run_2025`, and append it to the `days` vector.

## Adding a year

Create a new binary crate (e.g. `aoc2026`) with `aoclib = { path = "../aoclib" }` as a dependency, and add it to `members` in the root `Cargo.toml`.
