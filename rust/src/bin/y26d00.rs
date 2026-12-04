use std::collections::HashMap;
use std::ops::Mul;

const EXAMPLE: &str = include_str!("y26d00/example.txt");
const INPUT: &str = include_str!("y26d00/input.txt");

fn main() {
    part_one();
    part_two();
}

fn part_one() {
    let input = parse(INPUT);

    //TODO
    let sum = 0;

    println!("{sum:?}");
    assert_eq!(sum, 0)
}

fn part_two() {
    let input = parse(INPUT);

    let sum = 0;

    println!("{sum:?}");
    assert_eq!(sum, 0);
}

fn parse(input: &str) -> &str {
    input.trim()
}
