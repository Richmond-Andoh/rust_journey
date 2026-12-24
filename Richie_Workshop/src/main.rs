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


    let age = 23;
    let weight: u32 = 70;
    let age_message = if age >= 18 {
        "you are an adult"
    } else {
        "You're a minor"
    };

    println!("Age check: {}", age_message);
    println!("Weight: {}", weight);


    // Scaler Type Example
    let x: u32 = 10; // Non-negative 32-bit integer
    let num: i32 = -5; // Signed 32-bit integer, default for number if you don't specify type
    let temperature: f64 = 36.6; // 64-bit floating-point number for decimal values
    let is_student: bool = true; // Boolean type for true/false values
    let grade: char = 'A'; // Character type for single Unicode characters

    println!("Age: {}, Weight: {}, X: {}, Num: {}, Temperature: {}, Is Student: {}, Grade: {}", age, weight, x, num, temperature, is_student, grade);


    // Compound Type Example(lets you store multiple values in a single variable)

    //Tupple
    let person: (&str, u32) = ("Alice", 23);
    println!("{} is {} years old!", person.0, person.1);

    //Array
    let people: [&str; 5] = ["Kofi","Ama", "Kwame", "Kwaku", "Akosuah"];
    println!("People: {:?}", people);
}
