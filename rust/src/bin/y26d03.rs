use advent_of_code::linalg::{AABB, Vec2i};
use std::collections::HashSet;

const EXAMPLE: &str = include_str!("y26d03/example.txt");
const INPUT: &str = include_str!("y26d03/input.txt");

fn main() {
    part_one();
    part_two();
}

fn part_one() {
    let forest = parse(INPUT);

    let mut sum = 0;

    let size = forest.bbox.size();
    let max_size = size.x.max(size.y);

    for &t in &forest.trees {
        for s in 1..=max_size {
            if is_aligned_rect(&forest, t, s) {
                sum += 1
            }
        }
    }

    println!("{sum:?}");
    assert_eq!(sum, 300)
}

fn part_two() {
    let forest = parse(INPUT);

    let mut sum = 0;

    let size = forest.bbox.size();
    let max_size = size.x.max(size.y);

    for &t in &forest.trees {
        for sx in 1..=max_size {
            for sy in 0..=max_size {
                if is_rect(&forest, t, Vec2i { x: sx, y: sy }) {
                    sum += 1
                }
            }
        }
    }

    println!("{sum:?}");
    assert_eq!(sum, 1219)
}

/// Whether `p` is the top-left corner of a square of side `size` with trees on all four corners.
fn is_aligned_rect(f: &Forest, p: Vec2i, size: i32) -> bool {
    is_rect(f, p, Vec2i { x: size, y: 0 })
}

fn is_rect(f: &Forest, p: Vec2i, size: Vec2i) -> bool {
    f.get(p)
        && f.get(p + size)
        && f.get(p + size + Vec2i::new(size.y, -size.x))
        && f.get(p + Vec2i::new(size.y, -size.x))
}

struct Forest {
    trees: HashSet<Vec2i>,
    bbox: AABB,
}

impl Forest {
    fn get(&self, p: Vec2i) -> bool {
        self.trees.contains(&p)
    }
}

fn parse(input: &str) -> Forest {
    let mut trees: HashSet<Vec2i> = HashSet::new();
    let mut max_x = 0;
    let mut max_y = 0;

    for (y, l) in input.lines().map(str::trim).enumerate() {
        max_y = max_y.max(y as i32);
        for (x, c) in l.chars().enumerate() {
            max_x = max_x.max(x as i32);
            if c == '#' {
                trees.insert(Vec2i::new(x as i32, y as i32));
            }
        }
    }

    Forest {
        trees,
        bbox: AABB::new(Vec2i::new(0, 0), Vec2i::new(max_x, max_y)),
    }
}
