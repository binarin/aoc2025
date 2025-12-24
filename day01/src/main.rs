use std::fs;
use num::integer;

const DIAL_STEPS: i32 = 100;

fn main() {
    let input = fs::read_to_string("../inputs/01.txt").unwrap();
    let mut dial = 50;
    let mut zero_count = 0;
    let mut wrap_overs = 0;
    for rot in input.lines() {
        let steps : i32 = rot[1..].parse().unwrap();
        let wrap_delta: i32;
        (dial, wrap_delta) = if rot[0..1].eq("L") { rot_left(dial, steps) } else { rot_right(dial, steps) };
        wrap_overs += wrap_delta;
        assert!(dial >= 0);
        assert!(dial < DIAL_STEPS);
        if dial == 0 {
            zero_count += 1;
        }
    }
    println!("Zero count {zero_count}, wrap overs {wrap_overs}");
}

fn rot_left(dial: i32, steps: i32) -> (i32, i32) {
    eprintln!("==== Left {steps} from {dial}");
    let zero_start_corr = if dial == 0 { -1 } else { 0 };
    let dial = dial - steps;
    let wraps = integer::div_floor(dial - 1, DIAL_STEPS).abs() + zero_start_corr;
    let dial = integer::mod_floor(dial, DIAL_STEPS);
    eprintln!("=> {dial} ({wraps})");
    (dial, wraps)
}

fn rot_right(dial: i32, steps: i32) -> (i32, i32) {
    eprintln!("==== Right {steps} from {dial}");
    let dial = dial + steps;
    let wraps = integer::div_floor(dial, DIAL_STEPS);
    let dial = integer::mod_floor(dial, DIAL_STEPS);
    eprintln!("=> {dial} ({wraps})");
    (dial, wraps)
}

#[cfg(test)]
mod tests {
    use super::*;
    use num::integer;

    #[test]
    fn division() {
        assert_eq!(-2, integer::div_floor(-12, 8));
    }

    #[test]
    fn left_roll_over() {
        assert_eq!((82, 1), rot_left(50, 68));
        assert_eq!((82, 2), rot_left(50, 168));
    }

    #[test]
    fn left_without_roll_over() {
        assert_eq!((40, 0), rot_left(50, 10));
    }

    #[test]
    fn left_roll_over_to_zero() {
        assert_eq!((0, 2), rot_left(75, 175));
    }

    #[test]
    fn right() {
        assert_eq!((62, 0), rot_right(50, 12));
        assert_eq!((62, 1), rot_right(50, 112));
        assert_eq!((62, 2), rot_right(50, 212));
    }
}
