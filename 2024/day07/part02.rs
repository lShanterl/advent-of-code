const FILE_DATA: &str = include_str!("./input.txt");


fn traverse(equation: &(&i64, &Vec<i64>), current_idx: usize, current_value: i64) -> i64 {
    let desired_value = *equation.0;

    if current_idx == equation.1.len() {
        return if current_value == desired_value { desired_value } else { 0 };
    }

    let num = equation.1[current_idx];
    if desired_value < current_value { return 0; }
    
    return if 
        traverse(equation, current_idx + 1, format!("{}{}", current_value, num).parse::<i64>().unwrap_or(0)) != 0 || 
        traverse(equation, current_idx + 1, current_value + num) != 0 || 
        traverse(equation, current_idx + 1, current_value * num) != 0 

    {desired_value} 
    else {0}
}

fn main() {

    let start = std::time::Instant::now();

    let mut data: Vec<(i64, Vec<i64>)> = Vec::new();
    
    for line in FILE_DATA.lines() {
        let parts: Vec<&str> = line.split(": ").collect();
        let key: i64 = parts[0].parse().expect("Invalid number");
        let values: Vec<i64> = parts[1].split_whitespace()
                                      .map(|s| s.parse().expect("Invalid number"))
                                      .collect();
        data.push((key, values));
    }

    let mut total = 0;


    for (key, values) in &data { total += traverse(&(key, values), 0, 0); }

    println!("Elapsed: {:?}", start.elapsed());

    println!("Total: {}", total);
    
}