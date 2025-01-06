use std::time;
use image::ImageBuffer;

const FILE_DATA: &str = include_str!("./input.txt");

fn main() {

    let start = time::Instant::now();
    let mut seconds = 1;

    let width: i32 = 101;
    let height: i32 = 103;

    let mx = width / 2;
    let my = height / 2;

    let mut grid: Vec<Vec<char>> = vec![vec![' '; width as usize]; height as usize];


    loop{
        //let mut image: ImageBuffer<image::Rgba<u8>, Vec<u8>> = ImageBuffer::new(width as u32, height as u32);

        let (mut q1, mut q2, mut q3, mut q4) = (0, 0, 0, 0);
        let mut is_sus = false;

        //clear the grid
        for i in 0..height {
            for j in 0..width {
                grid[i as usize][j as usize] = ' ';
            }
        }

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
            grid[robot_position.0 as usize][robot_position.1 as usize] = '#';
            //image.put_pixel(robot_position.1 as u32, robot_position.0 as u32, image::Rgba([255, 255, 255, 255]));

            if robot_position.0 < my && robot_position.1 < mx {
                q1 += 1;
            } else if robot_position.0 > my && robot_position.1 < mx {
                q2 += 1;
            } else if robot_position.0 < my && robot_position.1 > mx {
                q3 += 1;
            } else if robot_position.0 > my && robot_position.1 > mx {
                q4 += 1;
            }
        }
        seconds += 1;
        let test_value = 123;

        if q1 < test_value && q2 < test_value && q3 < test_value && q4 < test_value {
            break;
        }
        //image.save(seconds.to_string() + ".png").unwrap();
    }
    


    for i in 0..height {
        for j in 0..width {
            print!("{}", grid[i as usize][j as usize]);
        }
        println!();
    }

    println!("Time: {}us", start.elapsed().as_micros());
    println!("Seconds: {}", seconds);

}
