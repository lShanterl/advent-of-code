use core::time;
use std::{collections::HashSet, fs::File, io::BufReader};
use std::io::BufRead;

fn traverse(current_number: usize, matches_vec : &Vec<u32>, memo : &mut Vec<u32>) -> u32
{
    let mut sum = 1;


    if matches_vec[current_number] == 0
    {
        return sum;
    }

    if memo[current_number] != 0
    {
        return memo[current_number];
    }
    
    for i in 0..matches_vec[current_number] as usize
    {
        sum += traverse(current_number + i + 1, &matches_vec, memo);
    }

    memo[current_number] = sum;
    sum
}

fn main() 
{ 
    let start = std::time::Instant::now();
    let file = File::open("./input.txt").expect("Unable to open the file");

    let buff_read = BufReader::new(file);
    let mut line_number: usize = 0;

    let mut set : HashSet<u32> = HashSet::new();
    let mut matches_vec : Vec<u32> = Vec::new();
    let mut sum : u32 = 0;

    for line in buff_read.lines()
    {
        let line = line.unwrap();
        let parts: Vec<&str> = line.split(':').nth(1).unwrap_or("").split('|').collect();

        set.clear();

        for winning in parts[0].trim().split_whitespace().filter_map(|n| n.parse().ok()) {
            set.insert(winning);
        }

        let mut matches : u32 = 0;
        for number in parts[1].trim().split_whitespace().filter_map(|n| n.parse().ok()){
            if set.contains(&number)
            {
                matches += 1;
            }
        }

        matches_vec.push(matches);
        line_number += 1;
    }
    let mut memo : Vec<u32> = vec![0; line_number];

    for i in 0..line_number
    {
        sum += traverse(i, &matches_vec, &mut memo);
    }
    println!("{}", memo.len());

    println!("Sum: {}", sum);

    let duration = start.elapsed();
    println!("Time elapsed: {:?}", duration);

}