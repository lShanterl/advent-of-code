use std::collections::HashMap;

const FILE_DATA: &str = include_str!("./input.txt");

struct Antenna {
    x: i32,
    y: i32
}

fn main() {
    let start = std::time::Instant::now();

    let mut grid: Vec<Vec<char>> = FILE_DATA.lines().map(|line| line.chars().collect()).collect();

    let mut antennas_map: HashMap::<char, Vec<Antenna>> = HashMap::new();
    
    for (y, row) in grid.iter().enumerate() {
        for (x, &symbol) in row.iter().enumerate() {
            if symbol != '.' {
                antennas_map
                    .entry(symbol)
                    .or_insert_with(Vec::new)
                    .push(Antenna { x: x as i32, y: y as i32 });
            }
        }
    }

    let mut count = 0;

    for (_, antennas) in antennas_map.iter() {
        for antenna in antennas {
            for other_antenna in antennas {

                let (dx, dy) = ((antenna.x - other_antenna.x), (antenna.y - other_antenna.y));
                if dx == 0 && dy == 0 {
                    continue;
                }
                let point = (antenna.x + dx, antenna.y + dy);
                if point.0 < 0 || point.1 < 0 || point.0 >= grid[0].len() as i32 || point.1 >= grid.len() as i32 {
                    continue;
                }
                
                grid[point.1 as usize][point.0 as usize] = '#';
            }
        }
    }

    count += grid.iter().flat_map(|row| row.iter()).filter(|&&c| c == '#').count();

    for row in grid.iter() {
        for c in row.iter() {
            print!("{}", c);
        }
        println!();
    }
    println!("Time elapsed: {}us", start.elapsed().as_micros());
    println!("Count: {}", count);
}