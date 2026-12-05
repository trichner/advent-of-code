use std::collections::HashSet;

const EXAMPLE: &str = include_str!("y26d05/example.txt");
const INPUT: &str = include_str!("y26d05/input.txt");

fn main() {
    part_one();
    // part_two();
}

fn part_one() {
    let mut reachable = HashSet::new();
    microwave(&mut reachable, FancyMicrowave::new(), 3);

    let sum = reachable.iter().sum::<i64>();

    println!("{sum:?}");
    assert_eq!(sum, 25445)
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

fn example_microwave(reachable: &mut HashSet<i64>, current: FancyMicrowave, depth: usize) {
    reachable.insert(current.state);
    if depth == 0 {
        return;
    }

    let next_depth = depth - 1;
    example_microwave(reachable, current.input(9), next_depth);
    example_microwave(reachable, current.mul(9), next_depth);
    example_microwave(reachable, current.div(2), next_depth);
    example_microwave(reachable, current.substitute('1', '9'), next_depth);
    example_microwave(reachable, current.oct(), next_depth);
    example_microwave(reachable, current.bksp(), next_depth);
}

fn microwave(reachable: &mut HashSet<i64>, current: FancyMicrowave, depth: usize) {
    reachable.insert(current.state);
    if depth == 0 {
        return;
    }

    let next_depth = depth - 1;
    microwave(reachable, current.oct(), next_depth);
    microwave(reachable, current.substitute('1', '9'), next_depth);
    microwave(reachable, current.input(9), next_depth);
    microwave(reachable, current.div(3), next_depth);
    microwave(reachable, current.substitute('0', '5'), next_depth);
    microwave(reachable, current.mul(9), next_depth);
    microwave(reachable, current.bksp(), next_depth);
    microwave(reachable, current.mul(7), next_depth);
    microwave(reachable, current.input(4), next_depth);
}

struct FancyMicrowave {
    state: i64,
}

impl FancyMicrowave {
    fn new() -> Self {
        return Self { state: 0 };
    }

    fn input(&self, value: i64) -> Self {
        FancyMicrowave {
            state: self.state * 10 + value,
        }
    }

    fn mul(&self, value: i64) -> Self {
        FancyMicrowave {
            state: self.state * value,
        }
    }

    fn bksp(&self) -> Self {
        FancyMicrowave {
            state: self.state / 10,
        }
    }

    fn div(&self, value: i64) -> Self {
        FancyMicrowave {
            state: self.state / value,
        }
    }

    fn substitute(&self, target: char, value: char) -> Self {
        let digits: String = self
            .state
            .to_string()
            .chars()
            .map(|c| if c == target { value } else { c })
            .collect();

        FancyMicrowave {
            state: digits.parse().unwrap(),
        }
    }

    fn oct(&self) -> Self {
        FancyMicrowave {
            state: format!("{:o}", self.state).parse::<i64>().unwrap(),
        }
    }
}
