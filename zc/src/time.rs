pub fn parse_time(value: &str) -> Result<String, String> {
    const MESSAGE: &str = "time must be HH:mm:ss (00:00:00-23:59:59)";
    let mut parts = value.split(':');
    let (Some(hours), Some(minutes), Some(seconds)) = (
        parse_two_digits(parts.next()),
        parse_two_digits(parts.next()),
        parse_two_digits(parts.next()),
    ) else {
        return Err(MESSAGE.to_owned());
    };
    if parts.next().is_some() || hours > 23 || minutes > 59 || seconds > 59 {
        return Err(MESSAGE.to_owned());
    }
    Ok(value.to_owned())
}

fn parse_two_digits(part: Option<&str>) -> Option<u8> {
    let part = part?;
    if part.len() != 2 || !part.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    part.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::parse_time;

    #[test]
    fn accepts_valid_times() {
        for time in ["00:00:00", "09:08:07", "23:59:59"] {
            assert_eq!(parse_time(time), Ok(time.to_owned()));
        }
    }

    #[test]
    fn rejects_invalid_times() {
        for time in [
            "24:00:00",
            "12:60:00",
            "12:00:60",
            "9:08:07",
            "09:8:07",
            "09:08:7",
            "09:08",
            "09:08:07:00",
            "09-08-07",
            "",
            "ab:cd:ef",
        ] {
            assert!(parse_time(time).is_err(), "accepted {time}");
        }
    }
}
