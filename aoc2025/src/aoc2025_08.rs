use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
};

use aoclib::{Runner, output, read_lines};

#[derive(Default)]
pub struct Aoc2025_08 {
    boxes: Vec<Point>,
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
        let name = self.name();
        let lines = read_lines(format!("inputs/{}_{}.txt", name.0, name.1));
        for line in lines {
            self.boxes.push(line.parse::<Point>().unwrap());
        }
    }

    fn part1(&mut self) -> Vec<String> {
        let boxes_len = self.boxes.len();
        let mut distances = Vec::new();
        for i in 0..boxes_len - 1 {
            for j in i + 1..boxes_len {
                distances.push((self.boxes[i].dist_to(&self.boxes[j]), i, j));
            }
        }

        distances.sort_by(|a, b| a.partial_cmp(b).unwrap());

        output("unresolved")
    }

    fn part2(&mut self) -> Vec<String> {
        output("unresolved")
    }
}

#[derive(Debug)]
struct Point(usize, usize, usize);

impl Point {
    fn dist_to(&self, other: &Point) -> f64 {
        let x = self.0.abs_diff(other.0) as f64;
        let y = self.1.abs_diff(other.1) as f64;
        let z = self.2.abs_diff(other.2) as f64;
        x * x + y * y + z * z
    }
}

impl FromStr for Point {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut trip = s.split(",");
        Ok(Point(
            trip.next().unwrap().parse::<usize>().unwrap(),
            trip.next().unwrap().parse::<usize>().unwrap(),
            trip.next().unwrap().parse::<usize>().unwrap(),
        ))
    }
}
