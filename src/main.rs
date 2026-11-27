use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess the number");

    let secret = rand::thread_rng().gen_range(1..=100);
    loop {
        println!("Please enter the number:");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(err) => {
                println!("Please enter a valid input");
                continue;
            }
        };

        match guess.cmp(&secret) {
            Ordering::Equal => {
                println!("You won!");
                break;
            }
            Ordering::Greater => println!("Too big"),
            Ordering::Less => println!("Too Low"),
        }
    }
}
