use core::time;

const FILE_DATA: &str = include_str!("./input.txt");

#[derive(Debug)]
struct Point {
    x : i64,
    y : i64
}

fn main() {
    let start = std::time::Instant::now();
    let lines: Vec<&str> = FILE_DATA.lines().filter(|line| !line.is_empty()).collect();

    let mut sum = 0;
    for line in lines.chunks(3) {

        let a: Vec<i64>= line[0].split_ascii_whitespace()
            .filter_map(|part| part[0..part.len() - 1].strip_prefix("X+").or(part.strip_prefix("Y+")))
            .map(|num| num.parse::<i64>().unwrap()).collect();

        let b: Vec<i64>= line[1].split_ascii_whitespace()
            .filter_map(|part| part[0..part.len() - 1].strip_prefix("X+").or(part.strip_prefix("Y+")))
            .map(|num| num.parse::<i64>().unwrap()).collect();

        let c: Vec<i64>= line[2].split_ascii_whitespace()
            .filter_map(|part| part[0..part.len() - 1].strip_prefix("X=").or(part.strip_prefix("Y=")))
            .map(|num| num.parse::<i64>().unwrap()).collect();


        let a: Point = Point { x: a[0], y: a[1] };
        let b: Point = Point { x: b[0], y: b[1] };
        let prize: Point = Point { x: c[0] + 10000000000000, y: c[1] + 10000000000000 };


        //a.x + b.x = prize.x // * b.y
        //a.y + b.y = prize.y // * -b.x

        let A = (a.x * b.y) + (a.y * -b.x);
        let PRIZE = (prize.x * b.y) + (prize.y * -b.x);

        if PRIZE % A != 0 {
            continue;
        }

        let found = PRIZE / A;

        let b = (-(a.x * found) + prize.x) / b.x;
        sum += found * 3 + b;
    } 

    println!("Time: {}us", start.elapsed().as_micros());
    println!("{}", sum);
}
