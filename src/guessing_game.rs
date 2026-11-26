// LESSON 1
use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn run() {
    const MAX_TRIES: u32 = 7;
    let secret = random_1_to_100();
    let mut tries: u32 = 0;

    let (won, tries) = loop {
        let input = read_line_trimmed("Guess a number from 1 to 100: ");

        if input == "q" {
            break (false, tries);
        }

        let input: u32 = match input.parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter an integer from 1 to 100!");
                continue;
            }
        };

        if !(1..=100).contains(&input) {
            println!("Please enter an integer from 1 to 100!");
            continue;
        }

        tries += 1;

        if input == secret {
            break (true, tries);
        }

        if input > secret {
            println!("Too big!");
        } else {
            println!("Too small!");
        }

        if tries >= MAX_TRIES {
            break (false, tries);
        }
    };

    let status = if won { "won" } else { "lost" };

    println!("You {status} after {tries} tries!");
    if !won {
        println!("Spoiler: The answer was {secret}");
    }
}

fn random_1_to_100() -> u32 {
    let micros = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_micros();
    (micros % 100) + 1
}

fn read_line_trimmed(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");
    input.trim().to_string()
}
