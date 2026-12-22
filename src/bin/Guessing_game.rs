use std::io;
use rand::RngExt;
use std::cmp::Ordering;
fn main() {
    println!("Guess the Number!");
    let secret_number = rand::rng().random_range(1..101);
    println!("Secret Number is : {}",secret_number);
    
    println!("Please input your guess");
    
    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("failed to read line");
    let guess: u32 = guess.trim().parse().expect("Please enter a number");

    println!("you guess: {}",guess);

    match guess.cmp(&secret_number){
        Ordering::Equal => println!("your guess is equal!"),
        Ordering::Greater => println!("greater"),
        Ordering::Less => println!("less")
    }
}