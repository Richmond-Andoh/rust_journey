// use std::io;
// use rand::prelude::*;

// fn main() {
//     println!("Guess the Number!");
//     // println!("Now Input your guess {}", "Below");

//     let secret_number = rand::thread_rng().gen_range(1..=100);
//     println!("The secret number is: {}", secret_number);

//     println!("Now Input your guess {}", "Below");


//     let mut guess_number = String::new();
//     io::stdin()
//        .read_line(&mut guess_number)
//        .expect("Failed to read Line");

//     println!("You guessed the number: {}", guess_number);
// }


use std::io;
use rand::prelude::*;

fn main() {
    println!("Guess the Number!");

    let secret_number = rand::rng().random_range(1..=100);

    println!("Now input your guess (1-100):");

    let mut guess_number = String::new();

    io::stdin()
        .read_line(&mut guess_number)
        .expect("Failed to read line");

    let guess_number: u32 = guess_number.trim()
        .parse()
        .expect("Please enter a valid number");

    println!("You guessed: {}", guess_number);

    if guess_number == secret_number {
        println!("You guessed correctly!");
    } else {
        println!("Wrong guess! The secret number was {}.", secret_number);
    }
}
