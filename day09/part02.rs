const FILE_DATA: &str = include_str!("./input.txt");

#[derive(Debug)]
struct Chunk {
    start: usize,
    size: usize
}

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

    let mut chunks: Vec<Chunk> = Vec::new();
    let mut free_space: Vec<Chunk> = Vec::new();

    let mut i = 0;
    let mut current_val = data[0];
    
    while i < data.len() {
        let start = i;
    
        while i < data.len() && data[i] == current_val {
            i += 1;
        }
    
        let end = i;
        
        let chunk = Chunk { start, size: end - start };

        if current_val >= 0 {
            chunks.push(chunk);
        } else {
            free_space.push(chunk);
        }
    
        if i < data.len() {
            current_val = data[i];
        }
    }

    let mut sum = 0;

    for chunk in chunks.iter().rev() {
        for space in free_space.iter_mut() {
            if chunk.start <= space.start {
                break
            }
            if space.size >= chunk.size{
                let id = data[chunk.start];

                data[space.start..space.start + chunk.size].fill(id);
                data[chunk.start..chunk.start + chunk.size].fill(-1);
                space.start += chunk.size;
                space.size -= chunk.size;

                break;
            }
        }
    }


    for (i, file_idx) in data.iter().enumerate() {
        if file_idx > &0 {
            sum += i as i64 * file_idx;
        }
    }

    println!("Elapsed: {:?}", start.elapsed());
    println!("{:?}", sum);

}