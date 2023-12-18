const FILE_DATA : &str = include_str!("input.txt");

fn main()
{
    let begin = std::time::Instant::now();

    let mut current_point: (i64, i64) = (0, 0);
    let mut boundaries: i64 = 0;

    let mut points: Vec<(i64, i64)> = FILE_DATA.lines().map(|line| {
        let parts: Vec<&str> = line.split_ascii_whitespace().collect();

        let hex: &str = parts[2].strip_prefix("(#").and_then(|s| s.strip_suffix(')')).unwrap();

        let distance: i64 = i64::from_str_radix(&hex[0..hex.len() - 1], 16).unwrap();

        let direction : (i64, i64) = match &hex[hex.len() - 1..]{
            "0" => (1, 0),
            "1" => (0, -1),
            "2" => (-1, 0),
            "3" => (0, 1),
            _ => panic!("Invalid direction")
        };

        boundaries += distance;

        current_point = (current_point.0 + direction.0 * distance, current_point.1 + direction.1 * distance);
        
        current_point
        }
    ).collect();

    points.reverse();
    points.push((0, 0));

    let mut shoelace_area = 0;

    for window in points.windows(2){
        let (x1, y1) = window[0];
        let (x2, y2) = window[1];
        shoelace_area += x1 * y2 - x2 * y1;
    }
    shoelace_area = shoelace_area.abs() / 2;

    // i = A - b / 2 + 1

    let i = shoelace_area - boundaries / 2 + 1;
    let result = i + boundaries;

    println!("{}", result);
    println!("{:?}", begin.elapsed());
}