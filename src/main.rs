use std::fs;

fn day01() {
    let file: String = fs::read_to_string("resources/day01.txt").expect("File not found");
    let mut current_position = 50;
    let mut part_one = 0;
    let mut part_two = 0;
    for line in file.lines() {

        let rotation = &line[1..].parse::<i32>().expect("Could not parse rotation");

        match line.chars().next() {
            Some('R') => {
                part_two += (current_position + rotation) / 100;
                current_position = (current_position + rotation) % 100;
            }
            Some('L') => {
                let reversed = (100 - current_position) % 100;
                part_two += (reversed + rotation) / 100;
                current_position = (current_position - rotation).rem_euclid(100);
            }
            _ => eprintln!("Unknown command: {}", line)
        }
        if current_position == 0 {
            part_one += 1;
        }
    }
    println!("Part One: {:?}", part_one);
    println!("Part Two: {:?}", part_two);
}

fn main() {
    day01();
}
