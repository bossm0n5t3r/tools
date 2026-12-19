use std::io::{self, Write};

use anyhow::Result;

use super::confirm_choice::ConfirmChoice;

pub fn confirm(message: &str, choice_count: usize) -> Result<ConfirmChoice> {
    let choices = match choice_count {
        2 => "[y/N]",
        3 => "[y/r/N]",
        _ => anyhow::bail!("Expected 2 or 3 choices, got {choice_count}"),
    };

    loop {
        print!("{message} {choices} ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        match input.trim().to_ascii_lowercase().as_str() {
            "y" | "yes" => return Ok(ConfirmChoice::Yes),
            "r" | "retry" if choice_count == 3 => return Ok(ConfirmChoice::Retry),
            "n" | "no" | "" => return Ok(ConfirmChoice::No),
            _ => println!("Please choose one of {choices}."),
        }
    }
}
