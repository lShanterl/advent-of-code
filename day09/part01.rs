use std::rc;

const FILE_DATA: &str = include_str!("./input.txt");



fn main() {
    let start = std::time::Instant::now();

    let mut data: Vec<i64> = Vec::new();

    let mut is_file = true;
    let mut cur_idx = 0;

    for c in FILE_DATA.chars() {
        let digit = c.to_digit(10).unwrap();

        if is_file {
            for _ in 0..digit {
                data.push(cur_idx);
            }
            cur_idx += 1;
        }else{
            for _ in 0..digit {
                data.push(-1);
            }
        }

        is_file = !is_file;
    }


    let mut left_idx = 0;
    let mut right_idx = data.len() - 1;

    loop {
        if left_idx >= right_idx {
            break;
        }
        while left_idx < right_idx && data[left_idx] != -1 {
            left_idx += 1;
        }

        while data[right_idx] == -1 && right_idx > left_idx {
            right_idx -= 1;
        }

        data[left_idx] = data[right_idx];
        data[right_idx] = -1;
    }

    let mut sum = 0;

    for (i, file_idx) in data.iter().enumerate() {
        if file_idx > &0 {
            sum += i as i64 * file_idx;
        }
    
    }

    println!("Elapsed: {:?}", start.elapsed());
    println!("{:?}", sum);

}
