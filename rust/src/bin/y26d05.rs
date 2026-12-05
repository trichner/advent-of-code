use std::collections::{HashSet, VecDeque};

fn main() {
    part_one();
    part_two();
}

#[derive(Clone, Copy)]
enum Op {
    Oct,
    Sub19,
    In9,
    Div3,
    Sub05,
    Mul9,
    Bksp,
    Mul7,
    In4,
}

const ALL_OPS: [Op; 9] = [
    Op::Oct,
    Op::Sub19,
    Op::In9,
    Op::Div3,
    Op::Sub05,
    Op::Mul9,
    Op::Bksp,
    Op::Mul7,
    Op::In4,
];

const MAX_DISPLAY: i64 = 9999;

fn successors(n: i64) -> impl Iterator<Item = i64> {
    ALL_OPS.iter().filter_map(move |&op| {
        // skip no-ops and values beyond the display
        Some(apply(op, n)).filter(|&next| next != n && next <= MAX_DISPLAY)
    })
}

fn apply(op: Op, n: i64) -> i64 {
    match op {
        Op::Oct => format!("{n:o}").parse().unwrap(),
        Op::Sub19 => substitute(n, '1', '9'),
        Op::In9 => n * 10 + 9,
        Op::Div3 => n / 3,
        Op::Sub05 => substitute(n, '0', '5'),
        Op::Mul9 => n * 9,
        Op::Bksp => n / 10,
        Op::Mul7 => n * 7,
        Op::In4 => n * 10 + 4,
    }
}

fn substitute(n: i64, target: char, value: char) -> i64 {
    n.to_string()
        .chars()
        .map(|c| if c == target { value } else { c })
        .collect::<String>()
        .parse()
        .unwrap()
}

fn part_one() {
    let mut reachable: HashSet<i64> = HashSet::from([0]);
    let mut frontier = vec![0];

    for _ in 0..3 {
        let mut next_frontier = Vec::new();
        for current in frontier {
            for next in successors(current) {
                if reachable.insert(next) {
                    next_frontier.push(next);
                }
            }
        }
        frontier = next_frontier;
    }

    let sum = reachable.iter().sum::<i64>();

    println!("{sum:?}");
    assert_eq!(sum, 25445)
}

fn part_two() {
    let mut reachable: HashSet<i64> = HashSet::from([0]);
    let mut candidates: VecDeque<i64> = VecDeque::from([0]);

    while let Some(current) = candidates.pop_front() {
        for next in successors(current) {
            if reachable.insert(next) {
                candidates.push_back(next);
            }
        }
    }

    let sum = reachable.iter().sum::<i64>();

    println!("{sum:?}");
    assert_eq!(sum, 38265882);
}
