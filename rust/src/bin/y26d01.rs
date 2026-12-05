use std::collections::HashMap;
use std::ops::Mul;

const EXAMPLE: &str = include_str!("y26d01/example.txt");
const INPUT: &str = include_str!("y26d01/input.txt");

fn main() {
    part_one();
    part_two();
}

fn part_one() {
    let freq = frequencies(INPUT);

    let mut by_freq: Vec<(i32, usize)> = freq.into_iter().collect();
    by_freq.sort_by(|a, b| b.1.cmp(&a.1));
    let top3 = &by_freq[..by_freq.len().min(3)];
    let sum = top3.iter().fold(1, |mut acc, (n, _)| acc.mul(n));
    println!("{sum:?}");
    assert_eq!(sum, 52416072)
}

fn part_two() {
    let freq = frequencies(INPUT);

    let mut by_freq: Vec<(i32, usize)> = freq.into_iter().collect();
    by_freq.sort_by(|a, b| b.1.cmp(&a.1).reverse());
    let top3 = &by_freq[..by_freq.len().min(3)];
    let sum = top3.iter().fold(1, |acc, (n, _)| acc.mul(n));
    println!("{sum:?}");
    assert_eq!(sum, 21901376);
}

fn frequencies(input: &str) -> HashMap<i32, usize> {
    let entries = parse(input);
    entries.iter().fold(HashMap::new(), |mut acc, entry| {
        *acc.entry(*entry).or_insert(0) += 1;
        acc
    })
}

fn parse(input: &str) -> Vec<i32> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|s| s.parse::<i32>().unwrap())
        .collect()
}
