const EXAMPLE: &str = include_str!("y26d02/example.txt");
const INPUT: &str = include_str!("y26d02/input.txt");

type Waypoint = u8;

const RED: Waypoint = 0;
const ORANGE: Waypoint = 1;
const YELLOW: Waypoint = 2;
const GREEN: Waypoint = 3;
const BLUE: Waypoint = 4;
const VIOLET: Waypoint = 5;

fn main() {
    part_one();
    part_two();
}

fn part_one() {
    let prog = parse(INPUT);

    let sum = run_program(prog);
    println!("{sum:?}");
    assert_eq!(sum, 3930)
}

fn part_two() {
    let prog = parse(INPUT);

    let mut freq = [0u32; 6];
    for &x in &prog {
        freq[x as usize] += 1;
    }

    let mut sum = 0;
    let mut previous = RED;
    for c in [RED, VIOLET, BLUE, GREEN, YELLOW, ORANGE] {
        let count = freq[c as usize];
        if count == 0 {
            continue;
        }
        sum += (count - 1) * 6 + (dist(previous, c) as u32);
        previous = c
    }

    println!("{sum:?}");
    assert_eq!(sum, 6433)
}

fn run_program(prog: Vec<Waypoint>) -> u32 {
    let mut pos = RED;

    let mut sum: u32 = 0;
    for p in prog {
        sum += dist(pos, p) as u32;
        pos = p;
    }

    sum
}

fn dist(from: Waypoint, mut to: Waypoint) -> u8 {
    if from >= to {
        to += 6;
    }
    return to - from;
}

fn parse(input: &str) -> Vec<Waypoint> {
    input
        .trim()
        .chars()
        .map(|c| match c {
            'r' => RED,
            'o' => ORANGE,
            'y' => YELLOW,
            'g' => GREEN,
            'b' => BLUE,
            'v' => VIOLET,
            _ => unreachable!(),
        })
        .collect()
}
