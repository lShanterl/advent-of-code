use std::{collections::HashMap, fs::File, io::BufReader};
use std::io::BufRead;

fn main() {

    let mut sum : u64 = 0;
    
    let file = File::open("./input.txt").expect("Unable to open the file");

    let buff_read = BufReader::new(file);
    let mut map: HashMap<u32, bool> = HashMap::new();


    for line in buff_read.lines()
    {
        let line = line.unwrap();
        let parts : Vec<&str> = line.split(':').nth(1).unwrap_or("").split('|').collect();

        let mut points : u32 = 0;
        map.clear();
    
        for winning in parts[0].trim().split_whitespace().filter_map(|n| n.parse().ok()) {
            map.insert(winning, true);
        }
        for number in parts[1].trim().split_whitespace().filter_map(|n| n.parse().ok()){
            if map.contains_key(&number){
                points += 1;
            }
        }
        if points > 0{
            sum += 2_u64.pow(points - 1);
        }
    }

    println!("{}",sum);
}