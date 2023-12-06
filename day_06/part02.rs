use std::cmp::min;

const FILE_DATA : &str = include_str!("./input.txt");

fn main()
{
    let time_start = std::time::Instant::now();

    let data : Vec<Vec<usize>> = FILE_DATA.lines().map(|line| {
        line.split(':').nth(1).unwrap().split_whitespace().map(|n| n.parse::<usize>().unwrap()).collect()
    }).collect();

    let time : &str = &data[0].iter().map(|n| n.to_string()).collect::<Vec<String>>().join("");
    let distance : &str = &data[1].iter().map(|n| n.to_string()).collect::<Vec<String>>().join("");
    
    let mut result : i64 = 1;

    let x : i64 = time.parse::<i64>().unwrap();
    let dst : i64 = distance.parse::<i64>().unwrap();
    let p : i64 = x / 2;
    let mut unique_ways : i64 = 0;
    let mut start : i64 = 0;
    let mut end : i64 = p;

    let mut margin : i64 = 0;
    while start <= end
    {
        let mid : i64 = (start + end) / 2;
        let current_distance : i64 = -mid.pow(2) + x * mid;
        if current_distance > dst
        {
            margin = mid;
            end = mid - 1;
        }
        else if current_distance < dst
        {
            start = mid + 1;
        }
        else {
            break;
        }
    }
    end = x;
    start = p + 1;
    
    unique_ways  += p - margin + 1;
    
    while start <= end
    {
        let mid : i64 = (start + end) / 2;
        let current_distance : i64 = -mid.pow(2) + x * mid;

        if current_distance > dst{
            margin = mid;
            start = mid + 1;
        }
        else if current_distance < dst{
            end = mid - 1;
        }
        else{
            break;
        }
    }
    unique_ways += margin - p;
    result *= unique_ways;

    println!("{:?}",result);
    println!("{:?}",time_start.elapsed());
}