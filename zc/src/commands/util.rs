use std::io::{self, Write};

use anyhow::Result;

pub fn confirm(message: &str) -> Result<bool> {
    loop {
        print!("{message} [y/N] ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        match input.trim().to_ascii_lowercase().as_str() {
            "y" | "yes" => return Ok(true),
            "n" | "no" | "" => return Ok(false),
            _ => println!("Please enter y, yes, n, or no."),
        }
    }
}
