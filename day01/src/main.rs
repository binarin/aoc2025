use std::fs;
fn main() {
    let input = fs::read_to_string("../inputs/01.txt").unwrap();
    let mut dial = 50;
    let mut zero_count = 0;
    for rot in input.lines() {
        let ccw = if rot[0..1].eq("L") { -1 } else { 1 };
        let steps : i32 = rot[1..].parse().unwrap();
        dial += ccw * steps;
        dial %= 100;
        if dial == 0 {
            zero_count += 1;
        }
    }
    println!("Zero count {zero_count}");
}
