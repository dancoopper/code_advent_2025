
fn main() {
    let line = include_str!("input.txt");

    // let lines_vec: Vec<&str> = input.lines().collect();
    // println!("{:?}", lines_vec);
    
    let mut starting_index = 95;

    let mut index: i16 = 50;
    let mut num_of_zero = 0;
    for input in line.lines(){

    let first_letter = input.chars().nth(0);
    
    let mut numbers = input.chars().skip(1).collect::<String>();
    let mut numbers = numbers.parse::<i16>().unwrap();

    
    if first_letter == Some('L') {
        numbers = numbers.rem_euclid(100);
        
        index = index - numbers;
        if index < 0{
            index  = index+100
        }
    }else{
        numbers = numbers.rem_euclid(100);
        index = index + numbers;
        if index > 99{
            index  = index-100
        }
    }
    if index == 0{
        num_of_zero = num_of_zero +1;
    }
    }
    println!("{}",num_of_zero);
}

