use std::cmp::min;

const FILE_DATA : &str = include_str!("./input.txt");

fn main()
{
    let start = std::time::Instant::now();

    let data : Vec<Vec<usize>> = FILE_DATA.lines().map(|line| {
        line.split(':').nth(1).unwrap().split_whitespace().map(|n| n.parse::<usize>().unwrap()).collect()
    }).collect();

    let time : &Vec<usize> = &data[0];
    let distance : &Vec<usize> = &data[1];
    
    let mut result : i32 = 1;

    for i in 0..time.len()
    {
        // -x^2 + t

        let x : i32 = time[i] as i32;
        let dst : i32 = distance[i] as i32;
        let mid : i32 = x / 2;

        let mut left : i32 = mid;
        let mut right : i32 = mid + 1;

        let mut unique_ways : i32 = 0;

        let mut current_distance : i32 = -mid.pow(2) + x * left;

        while left >= 0 && current_distance > dst
        {
            unique_ways += 1;
            left -= 1;
            current_distance = -left.pow(2) + x * left;
        }

        current_distance = -mid.pow(2) + x * right;

        while right <= x && current_distance > dst
        {
            unique_ways += 1;
            right += 1;
            current_distance = -right.pow(2) + x * right;
        }

        result *= unique_ways;
    }

    println!("{:?}",result);
    println!("{:?}",start.elapsed());
}