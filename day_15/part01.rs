const  FILE_DATA : &str = include_str!("./input.txt");

fn main()
{
    let begin = std::time::Instant::now();

    let mut sum : usize = 0;

    let lines : Vec<&str> = FILE_DATA.split(',').collect();

    for line in lines{
        let mut hash :usize = 0;

        for c in line.chars(){
            hash += c as usize;
            hash *= 17;
            hash %= 256;
        }

        sum += hash;
    }


    println!("{}", sum);
    println!("{:?}", begin.elapsed());
}