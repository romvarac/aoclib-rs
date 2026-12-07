use std::collections::{HashMap, VecDeque};

use aoclib::{Runner, output, read_lines};

#[derive(Default)]
pub struct Aoc2026_06 {
    lights: Wiring,
}

impl Aoc2026_06 {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Undirected wiring between lights, with IDs interned to indices.
#[derive(Default)]
struct Wiring {
    ids: Vec<String>,
    neighbors: Vec<Vec<usize>>,
}

impl Wiring {
    fn index_of(&mut self, index: &mut HashMap<String, usize>, id: &str) -> usize {
        *index.entry(id.to_string()).or_insert_with(|| {
            self.ids.push(id.to_string());
            self.neighbors.push(Vec::new());
            self.ids.len() - 1
        })
    }

    fn connect(&mut self, a: usize, b: usize) {
        if !self.neighbors[a].contains(&b) {
            self.neighbors[a].push(b);
            self.neighbors[b].push(a);
        }
    }

    fn distances_from(&self, start: usize) -> Vec<usize> {
        let mut dist = vec![usize::MAX; self.ids.len()];
        dist[start] = 0;
        let mut queue = VecDeque::from([start]);
        while let Some(node) = queue.pop_front() {
            for &next in &self.neighbors[node] {
                if dist[next] == usize::MAX {
                    dist[next] = dist[node] + 1;
                    queue.push_back(next);
                }
            }
        }
        dist
    }
}

fn parse_wiring<S: AsRef<str>>(lines: &[S]) -> Wiring {
    let mut wiring = Wiring::default();
    let mut index = HashMap::new();
    for line in lines
        .iter()
        .map(|l| l.as_ref().trim())
        .filter(|l| !l.is_empty())
    {
        let (light, others) = line
            .split_once('-')
            .unwrap_or_else(|| panic!("missing '-' in line {line:?}"));
        let a = wiring.index_of(&mut index, light.trim());
        for other in others.split(',').map(str::trim).filter(|o| !o.is_empty()) {
            let b = wiring.index_of(&mut index, other);
            wiring.connect(a, b);
        }
    }
    wiring
}

type Point = (i64, i64);

/// Places every light on an N×N grid, up to rotation and reflection.
///
/// Corner `a` goes at (0,0) and a corner `b` one side away at (N-1,0), so a
/// light at (x,y) is x+y steps from `a` and N-1-x+y steps from `b`.
fn grid_positions(wiring: &Wiring) -> (usize, Vec<Point>) {
    let count = wiring.ids.len();
    let side = count.isqrt();
    assert!(
        side * side == count,
        "{count} lights do not form a square grid"
    );
    if side == 1 {
        return (1, vec![(0, 0)]);
    }

    let corners: Vec<usize> = (0..count)
        .filter(|&i| wiring.neighbors[i].len() == 2)
        .collect();
    assert_eq!(
        corners.len(),
        4,
        "expected 4 corner lights, found {}",
        corners.len()
    );

    let from_a = wiring.distances_from(corners[0]);
    let b = corners[1..]
        .iter()
        .copied()
        .find(|&c| from_a[c] == side - 1)
        .expect("a corner always has two neighbouring corners");
    let from_b = wiring.distances_from(b);

    let span = side as i64 - 1;
    let positions = (0..count)
        .map(|i| {
            let (da, db) = (from_a[i] as i64, from_b[i] as i64);
            ((da - db + span) / 2, (da + db - span) / 2)
        })
        .collect();
    (side, positions)
}

fn middle_light(wiring: &Wiring) -> &str {
    let (side, positions) = grid_positions(wiring);
    assert!(
        side % 2 == 1,
        "a {side}x{side} grid has no single middle light"
    );
    let mid = (side / 2) as i64;
    let middle = positions
        .iter()
        .position(|&p| p == (mid, mid))
        .expect("the grid has a light at every position");
    &wiring.ids[middle]
}

/// The 8 rotations and reflections of the plane.
const ORIENTATIONS: [fn(Point) -> Point; 8] = [
    |(x, y)| (x, y),
    |(x, y)| (-y, x),
    |(x, y)| (-x, -y),
    |(x, y)| (y, -x),
    |(x, y)| (-x, y),
    |(x, y)| (y, x),
    |(x, y)| (x, -y),
    |(x, y)| (-y, -x),
];

/// Rotates, flips and moves the grid so each anchor light sits at its given
/// coordinates, then returns where `target` ends up.
fn oriented_position(wiring: &Wiring, anchors: &[(&str, Point)], target: &str) -> Point {
    let (_, positions) = grid_positions(wiring);
    let position_of = |id: &str| {
        let i = wiring
            .ids
            .iter()
            .position(|known| known == id)
            .unwrap_or_else(|| panic!("no light with ID {id}"));
        positions[i]
    };

    let (first_id, first_at) = anchors[0];
    let first = position_of(first_id);
    let place = |orient: fn(Point) -> Point, p: Point| {
        let (dx, dy) = orient((p.0 - first.0, p.1 - first.1));
        (first_at.0 + dx, first_at.1 + dy)
    };
    let orient = ORIENTATIONS
        .into_iter()
        .find(|&orient| {
            anchors
                .iter()
                .all(|&(id, at)| place(orient, position_of(id)) == at)
        })
        .expect("no rotation or flip puts every anchor light in place");
    place(orient, position_of(target))
}

impl Runner for Aoc2026_06 {
    fn name(&self) -> (usize, usize) {
        (2026, 6)
    }

    fn parse(&mut self) {
        let (year, day) = self.name();
        self.lights = parse_wiring(&read_lines(format!("inputs/{year}_{day}.txt")));
    }

    fn part1(&mut self) -> Vec<String> {
        output(middle_light(&self.lights))
    }

    fn part2(&mut self) -> Vec<String> {
        let anchors = [("1", (47, 30)), ("2", (29, 59)), ("3", (56, 35))];
        let (x, y) = oriented_position(&self.lights, &anchors, "2026");
        output(format!("{x},{y}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Wiring {
        parse_wiring(&["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"])
    }

    #[test]
    fn finds_light_6_in_middle_of_example_grid() {
        assert_eq!(middle_light(&example()), "6");
    }

    #[test]
    fn places_light_7_at_12_22_when_example_is_oriented() {
        let anchors = [("1", (11, 20)), ("2", (10, 22)), ("3", (12, 20))];
        assert_eq!(oriented_position(&example(), &anchors, "7"), (12, 22));
    }
}
