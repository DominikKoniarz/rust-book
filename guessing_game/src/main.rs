use std::{cmp::Ordering, io};

use rand::prelude::*;

fn main() {
    let a = [1, 2, 3, 4, 5];

    let mut index = 0;

    while index < 5 {
        println!("{:?}", a[index]);

        index += 1;
    }

    let secret_number = rand::rng().random_range(1..=100);

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
