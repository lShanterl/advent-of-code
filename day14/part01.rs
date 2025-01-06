use std::time;

const FILE_DATA: &str = include_str!("./input.txt");

fn main() {

    let start = time::Instant::now();
    let seconds = 100;

    let width: i32 = 101;
    let height: i32 = 103;

    let mx = width / 2;
    let my = height / 2;

    let mut grid: Vec<Vec<i32>> = vec![vec![0; width as usize]; height as usize];

    for line in FILE_DATA.lines() {
        let parts: Vec<&str> = line.split_ascii_whitespace().collect();
        
        let (px, py): (i32, i32) = {
            let values: Vec<i32> = parts[0][2..]
            .split(",")
            .map(|num| num.parse::<i32>().unwrap())
            .collect();

            (values[0], values[1])
        };
        let (vx, vy): (i32, i32) = {
            let values: Vec<i32> = parts[1][2..]
            .split(",")
            .map(|num| num.parse::<i32>().unwrap())
            .collect();

            (values[0], values[1])
        };

        let robot_position: (i32, i32) = (
            (py + (vy * seconds)).rem_euclid(height),
            (px + (vx * seconds)).rem_euclid(width)
        );
        grid[robot_position.0 as usize][robot_position.1 as usize] += 1;

    }

    let mut quadrants: Vec<i32> = vec![0; 4];

    for i in 0..my {
        for j in 0..mx {
            quadrants[0] += grid[i as usize][j as usize];
        }
    }
    for i in my + 1..height {
        for j in 0..mx {
            quadrants[1] += grid[i as usize][j as usize];
        }
    }
    for i in 0..my {
        for j in mx + 1..width {
            quadrants[2] += grid[i as usize][j as usize];
        }
    }
    for i in my + 1..height {
        for j in mx + 1..width {
            quadrants[3] += grid[i as usize][j as usize];
        }
    }

    let sum = quadrants[0] * quadrants[1] * quadrants[2] * quadrants[3];

    println!("Time: {}us", start.elapsed().as_micros());
    println!("{}", sum);

}
