const EXAMPLE: &str = include_str!("y26d04/example.txt");
const INPUT: &str = include_str!("y26d04/input.txt");

fn main() {
    part_one();
    part_two();
}

type Barcode = Vec<Color>;
type Color = u8;

const ANY: Color = b'?';

fn part_one() {
    let input = parse(INPUT);

    let mut sum = 0;

    for barcode in input {
        for l in 1..=barcode.len() {
            if test_len(&barcode, l) {
                sum += l;
                break;
            }
        }
    }

    println!("{sum:?}");
    assert_eq!(sum, 8023)
}

fn part_two() {
    let barcode = parse(INPUT).concat();

    let mut sum = 0;

    for l in 1..=barcode.len() {
        if test_len(&barcode, l) {
            sum += l;
            break;
        }
    }

    println!("{sum:?}");
    assert_eq!(sum, 1524)
}

fn test_len(barcode: &Barcode, len: usize) -> bool {
    let mut matching = vec![ANY; len];
    for i in 0..barcode.len() {
        let p = i % len;
        if barcode[i] == ANY {
            continue;
        }

        let slot = matching[p];
        if slot != ANY && slot != barcode[i] {
            return false;
        }
        matching[p] = barcode[i];
    }

    true
}

fn parse(input: &str) -> Vec<Barcode> {
    input.lines().map(str::trim).map(parse_barcode).collect()
}

fn parse_barcode(barcode: &str) -> Barcode {
    barcode
        .bytes()
        .inspect(|c| assert!(b"roygbv?".contains(c), "invalid color {:?}", *c as char))
        .collect()
}
