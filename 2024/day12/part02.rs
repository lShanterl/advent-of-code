const FILE_DATA: &str = include_str!("./input.txt");
const DIRECTIONS: [(i64, i64); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];

fn is_friendly(grid: &Vec<Vec<char>>, x: i64, y: i64, symbol: char) -> bool {
    if x < 0 || y < 0 || x >= grid.len() as i64 || y >= grid[0].len() as i64 {
        return false;
    }

    grid[x as usize][y as usize] == symbol
}

fn get_garden_plot(grid: &Vec<Vec<char>>, visited: &mut Vec<Vec<bool>>, x: i64, y: i64) -> (Vec<(usize, usize)>, usize) {
    let mut garden_plot: Vec<(usize, usize)> = vec![];
    let mut stack = vec![(x, y)];

    let symbol = grid[x as usize][y as usize];
    let mut corners = 0;

    while !stack.is_empty() {
        let (x, y) = stack.pop().unwrap();
        
        if visited[x as usize][y as usize] {
            continue;
        }

        visited[x as usize][y as usize] = true;
        garden_plot.push((x as usize, y as usize));

        for &(dx, dy) in DIRECTIONS.iter() {
            let nx = x + dx;
            let ny = y + dy;
            if is_friendly(grid, nx, ny, symbol) && !visited[nx as usize][ny as usize] {
                stack.push((nx, ny));
            }
        }

        let bottom = is_friendly(&grid, x + 1, y, symbol);
        let top = is_friendly(&grid, x - 1, y, symbol);
        let left = is_friendly(&grid, x, y - 1, symbol);
        let right = is_friendly(&grid, x, y + 1, symbol);

        //positive corners

        if !left && !top {
            corners += 1;
        }
        if !right && !top {
            corners += 1;
        }
        if !left && !bottom {
            corners += 1;
        }
        if !right && !bottom {
            corners += 1;
        }

        //"negative" corners

        let top_right = is_friendly(&grid, x - 1, y + 1, symbol);
        let top_left = is_friendly(&grid, x - 1, y - 1, symbol);
        let bottom_right = is_friendly(&grid, x + 1, y + 1, symbol);
        let bottom_left = is_friendly(&grid, x + 1, y - 1, symbol);

        if right && bottom && !bottom_right {
            corners += 1;
        }

        if left && bottom && !bottom_left {
            corners += 1;
        }

        if right && top && !top_right {
            corners += 1;
        }

        if left && top && !top_left {
            corners += 1;
        }
    }

    (garden_plot, corners)
}

fn main() {
    let start = std::time::Instant::now();

    let grid: Vec<Vec<char>> = FILE_DATA.lines().map(|line| line.chars().collect()).collect();
    let mut visited: Vec<Vec<bool>> = vec![vec![false; grid[0].len()]; grid.len()];

    let mut garden_plots: Vec<(Vec<(usize, usize)>, usize)> = vec![];

    for x in 0..grid.len() {
        for y in 0..grid[0].len() {
            if !visited[x][y] {
                garden_plots.push(get_garden_plot(&grid, &mut visited, x as i64, y as i64));
            }
        }
    }

    let mut sum = 0;

    for (garden_plot, perimeter) in garden_plots.iter() {
        sum += garden_plot.len() * perimeter;
    }

    println!("Elapsed: {:?}", start.elapsed());

    println!("{}", sum);


}
