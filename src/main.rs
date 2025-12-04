
fn main() {
    //let line = include_str!("input.txt");

    let line = include_str!("input.txt"); // added line so that the answer should be 16 for day 1 part 2

    //let mut starting_index = 95;

    let mut index: i16 = 50; // starting index
    let mut num_of_zero = 0;

    println!("dial is at 50");

    for input in line.lines() {
        let first_letter = input.chars().nth(0);

        let numbers = input.chars().skip(1).collect::<String>();
        let mut numbers = numbers.parse::<i16>().unwrap();

        if first_letter == Some('L') {
            print!("the dial is rotated L{:?}", numbers);

            let mut old_numbers = numbers.clone();
            numbers = numbers.rem_euclid(100);

            old_numbers = old_numbers - numbers;

            if index != 0 && numbers > index {
                num_of_zero = num_of_zero + 1;
            }

            index = index - numbers;
            if index < 0 {
                index = index + 100
            }
            num_of_zero = num_of_zero + (old_numbers / 100);
            println!(
                " to point at {:?}; passing 0 {:?} times",
                index,
                old_numbers / 100
            );
        } else {
            print!("the dial is rotated R{:?}", numbers);
            let mut old_numbers = numbers.clone();
            numbers = numbers.rem_euclid(100);

            old_numbers = old_numbers - numbers;

            if index != 0 && numbers > (100-index) {
                num_of_zero = num_of_zero + 1;
            }

            index = index + numbers;

            if index > 99 {
                index = index - 100
            }
            num_of_zero = num_of_zero + (old_numbers / 100);
            println!(
                " to point at {:?}; passing 0 {:?} times",
                index,
                old_numbers / 100
            );
        }
        if index == 0 {
            num_of_zero = num_of_zero + 1;
        }
    }
    println!("{}", num_of_zero);
}
