const FILE_DATA: &str = include_str!("./input.txt");
const DIRECTIONS: [(i64, i64); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];

fn get_garden_plot(grid: &Vec<Vec<char>>, visited: &mut Vec<Vec<bool>>, x: i64, y: i64) -> (Vec<(usize, usize)>, usize) {
    let mut garden_plot: Vec<(usize, usize)> = vec![];
    let mut stack = vec![(x, y)];

    let symbol = grid[x as usize][y as usize];
    let mut perimeter = 0;

    while !stack.is_empty() {
        let (x, y) = stack.pop().unwrap();
        
        if visited[x as usize][y as usize] {
            continue;
        }

        visited[x as usize][y as usize] = true;
        garden_plot.push((x as usize, y as usize));

        for (dx, dy) in DIRECTIONS.iter() {
            let nx = x + dx;
            let ny = y + dy;

            if nx < 0 || ny < 0 || nx >= grid.len() as i64 || ny >= grid[0].len() as i64 {
                perimeter += 1;
                continue;
            }

            if visited[nx as usize][ny as usize] {
                if grid[nx as usize][ny as usize] != symbol {
                    perimeter += 1;
                }
                continue;
            }
            
            if grid[nx as usize][ny as usize] == symbol {
                stack.push((nx, ny));
            } else {
                perimeter += 1;
            }
        }
    }

    (garden_plot, perimeter)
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
