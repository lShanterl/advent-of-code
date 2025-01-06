use std::{collections::HashMap, hash::Hash};

const FILE_DATA: &str = include_str!("./input.txt");

fn count_digits(num: i128) -> usize {
    let mut count = 0;
    let mut n = num;
    while n > 0 {
        n /= 10;
        count += 1;
    }
    count
}

fn split_number(num: i128) -> (i128, i128) {
    let len = count_digits(num);
    if len % 2 != 0 {
        return (-1, -1);
    }

    let middle = len / 2;

    let mut first = 0;
    let mut second = 0;

    let mut num = num;

    for i in 0..middle {
        let digit = num % 10;
        first += digit * 10_i128.pow(i as u32);
        num /= 10;
    }
    for i in middle..len {
        let digit = num % 10;
        second += digit * 10_i128.pow((i - middle) as u32);
        num /= 10;
    }

    (second, first)
}

fn blink(stones: &mut HashMap<i128, i128>) {
    let mut new_stones: HashMap<i128, i128> = HashMap::new();

    for (stone, count) in stones.iter() {
        if *stone == 0 {
            new_stones.entry(1).and_modify(|e| *e += count).or_insert(*count);
        } else if count_digits(*stone) % 2 == 0 {
            let (n1, n2) = split_number(*stone);
            new_stones.entry(n1).and_modify(|e| *e += count).or_insert(*count);
            new_stones.entry(n2).and_modify(|e| *e += count).or_insert(*count);
        } else {
            let new_stone = *stone * 2024;
            new_stones.entry(new_stone).and_modify(|e| *e += count).or_insert(*count);
        }
    }

    *stones = new_stones;
}

fn main() {
    let start = std::time::Instant::now();
    
    let numbers: Vec<i128> = FILE_DATA.split(" ").map(|x| x.parse::<i128>().unwrap()).collect();

    let mut stones: HashMap<i128, i128> = HashMap::new();
    
    for num in numbers {
        stones.entry(num).and_modify(|e| *e += 1).or_insert(1);
    }
 
    for _ in 0..75 {
        blink(&mut stones);
    }
    let sum: i128 = stones.values().sum();

    println!("Time: {:?}", start.elapsed());
    println!("Sum {:?}", sum);
}
