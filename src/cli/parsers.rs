use std::time::Duration;

use clap::error::{Error, ErrorKind};

use crate::model::{Length, Margin};

/// Parses the different values that may be supplied as a HTML scale value
/// via the CLI.
///
/// # Errors
/// Returns an [Error] if the parsed number is not in the range `0.1..=2`.
pub(crate) fn parse_html_scale(arg: &str) -> Result<f64, Error> {
    if arg.is_empty() {
        return Err(Error::new(ErrorKind::InvalidValue));
    }

    if let Ok(value) = arg.parse::<f64>()
        && (0.1f64..=2f64).contains(&value)
    {
        return Ok(value);
    };

    Err(Error::new(ErrorKind::InvalidValue))
}

/// Parses the different values that may be supplied as a [Margin] value
/// via the CLI.
///
/// The comma-separated values are interpreted as follows:
/// * One value: a circumferential margin.
/// * Two values: a vertical and a horizontal margin.
/// * Four values: the left, top, right and bottom margin.
///
/// # Errors
/// Returns an [Error] for any other number of values or if a value is not a valid [Length].
pub(crate) fn parse_margin(arg: &str) -> Result<Margin, Error> {
    if arg.is_empty() {
        return Err(Error::new(ErrorKind::InvalidValue));
    }

    let split = arg.split(",").map(|v| v.trim()).collect::<Vec<&str>>();

    // One circumferential margin.
    if split.len() == 1
        && let Ok(margin) = split.first().unwrap().parse::<Length>()
    {
        return Ok(Margin::circumferential(margin));
    }

    // A vertical and horizontally symmetric margin.
    if split.len() == 2
        && let Ok(vertical) = split[0].parse::<Length>()
        && let Ok(horizontal) = split[1].parse::<Length>()
    {
        return Ok(Margin::symmetric(horizontal, vertical));
    }

    // A custom margin specified from left, top, right and bottom margin values.
    if split.len() == 4
        && let Ok(left) = split[0].parse::<Length>()
        && let Ok(top) = split[1].parse::<Length>()
        && let Ok(right) = split[2].parse::<Length>()
        && let Ok(bottom) = split[3].parse::<Length>()
    {
        return Ok(Margin::from_ltrb(left, top, right, bottom));
    }

    Err(Error::new(ErrorKind::InvalidValue))
}

/// Parses a timeout which is specified in seconds via the CLI.
///
/// # Errors
/// Returns a description of the supported values if `arg` is not a positive integer.
pub(crate) fn parse_timeout(arg: &str) -> Result<Duration, &'static str> {
    match arg.parse::<u32>() {
        Ok(seconds) if seconds > 0 => Ok(Duration::from_secs(seconds.into())),
        _ => Err("expected a positive number of whole seconds"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parses `arg` and returns the margins in inches in the order left, top, right, bottom.
    fn ltrb(arg: &str) -> [f64; 4] {
        let margin = parse_margin(arg).unwrap();
        [margin.left, margin.top, margin.right, margin.bottom]
            .map(|length| length.to_inches().round())
    }

    #[test]
    fn margin_with_one_value_applies_to_all_sides() {
        assert_eq!(ltrb("2in"), [2.0, 2.0, 2.0, 2.0]);
    }

    #[test]
    fn margin_with_two_values_is_vertical_then_horizontal() {
        assert_eq!(ltrb("1in,2in"), [2.0, 1.0, 2.0, 1.0]);
    }

    #[test]
    fn margin_with_four_values_is_left_top_right_bottom() {
        assert_eq!(ltrb("1in, 2in, 3in, 4in"), [1.0, 2.0, 3.0, 4.0]);
    }

    #[test]
    fn invalid_margins_are_rejected() {
        for arg in [
            "",
            "abc",
            "1in,",
            "1in,2in,3in",
            "1in,2in,3in,4in,5in",
            "1px",
        ] {
            assert!(parse_margin(arg).is_err(), "{arg:?} should be rejected");
        }
    }

    #[test]
    fn timeout_is_a_positive_number_of_seconds() {
        assert_eq!(parse_timeout("1"), Ok(Duration::from_secs(1)));
        assert_eq!(parse_timeout("300"), Ok(Duration::from_secs(300)));
        for arg in ["", "0", "-1", "1.5", "10s", "abc"] {
            assert!(parse_timeout(arg).is_err(), "{arg:?} should be rejected");
        }
    }

    #[test]
    fn html_scale_is_limited_to_the_supported_range() {
        for (arg, expected) in [("0.1", 0.1), ("1", 1.0), ("2", 2.0)] {
            assert_eq!(parse_html_scale(arg).unwrap(), expected);
        }
        for arg in ["", "0", "0.09", "2.1", "-1", "NaN", "abc"] {
            assert!(parse_html_scale(arg).is_err(), "{arg:?} should be rejected");
        }
    }
}
