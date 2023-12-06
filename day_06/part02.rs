use std::cmp::min;

const FILE_DATA : &str = include_str!("./input.txt");

fn main()
{
    let start = std::time::Instant::now();

    let data : Vec<Vec<usize>> = FILE_DATA.lines().map(|line| {
        line.split(':').nth(1).unwrap().split_whitespace().map(|n| n.parse::<usize>().unwrap()).collect()
    }).collect();

    let time : &str = &data[0].iter().map(|n| n.to_string()).collect::<Vec<String>>().join("");
    let distance : &str = &data[1].iter().map(|n| n.to_string()).collect::<Vec<String>>().join("");
    
    let mut result : i64 = 1;

        let x : i64 = time.parse::<i64>().unwrap();
        let dst : i64 = distance.parse::<i64>().unwrap();
        let mid : i64 = x / 2;

        let mut left : i64 = mid;
        let mut right : i64 = mid + 1;

        let mut unique_ways : i64 = 0;

        let mut current_distance : i64 = -mid.pow(2) + x * left;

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

    println!("{:?}",result);
    println!("{:?}",start.elapsed());
}