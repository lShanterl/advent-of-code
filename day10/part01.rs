use std::collections::HashSet;

const FILE_DATA : &str = include_str!("./input.txt");



fn main() {
    let start = std::time::Instant::now();

    let mut grid: Vec<Vec<i64>> = Vec::new();
    let mut trail_heads: Vec<(i64, i64)> = Vec::new();

    for (y, line) in FILE_DATA.lines().enumerate() {
        let mut row: Vec<i64> = Vec::new();
        for (x, c) in line.chars().enumerate() {
            row.push(c.to_digit(10).unwrap() as i64);
            if c == '0' {
                trail_heads.push((x as i64, y as i64));
            }
        }
        grid.push(row);
    }


    let dirs = vec![(0, 1), (0, -1), (1, 0), (-1, 0)];
    let mut sum = 0;

    let mut visited = vec![vec![false; grid[0].len()]; grid.len()];

    for trail_head in trail_heads.iter() {

        let mut queue: Vec<(i64, i64)> = Vec::new();

        for row in visited.iter_mut() {
            for val in row.iter_mut() {
                *val = false;
            }
        }

        queue.push(*trail_head);

        while !queue.is_empty() {
            let (x, y) = queue.pop().unwrap();
            let val = grid[y as usize][x as usize];

            if visited[y as usize][x as usize] {
                continue;
            }
            visited[y as usize][x as usize] = true;
            

            if val == 9 {
                sum += 1;
                continue;
            }

            for dir in dirs.iter() {
                let new_x = x + dir.0;
                let new_y = y + dir.1;

                if new_x < 0 || new_x >= grid[0].len() as i64 || new_y < 0 || new_y >= grid.len() as i64 {
                    continue;
                }

                if grid[new_y as usize][new_x as usize] == val + 1 {
                    queue.push((new_x, new_y));
                }
            }
        }

    }

    println!("Time: {}us", start.elapsed().as_micros());
    println!("Sum: {}", sum);
}
