use std::io::{self, Write};

use anyhow::Result;

use super::confirm_choice::ConfirmChoice;

pub fn confirm(message: &str) -> Result<ConfirmChoice> {
    loop {
        print!("{message} [y/r/N] ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        match input.trim().to_ascii_lowercase().as_str() {
            "y" | "yes" => return Ok(ConfirmChoice::Yes),
            "r" | "retry" => return Ok(ConfirmChoice::Retry),
            "n" | "no" | "" => return Ok(ConfirmChoice::No),
            _ => println!("Please enter y, yes, r, retry, n, or no."),
        }
    }
}
