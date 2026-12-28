use std::num::ParseFloatError;
use std::str::FromStr;
use std::{error::Error, fmt};

/// Represents a length.
#[derive(Clone, Copy, Debug, Default)]
pub struct Length {
    /// Stores the length in meters which is the SI base unit for measuring length.
    value: f64,
}

impl Length {
    /// Creates a new [Length] from the given value in `centimeters`.
    pub fn from_centimeters(centimeters: f64) -> Self {
        Length {
            value: centimeters * 0.01,
        }
    }

    /// Creates a new [Length] from the given value in `decimeters`.
    pub fn from_decimeters(decimeters: f64) -> Self {
        Length {
            value: decimeters * 0.1,
        }
    }

    /// Creates a new [Length] from the given value in `feet`.
    pub fn from_feet(feet: f64) -> Self {
        Length {
            value: feet * 0.3048,
        }
    }

    /// Creates a new [Length] from the given value in `inches`.
    pub fn from_inches(inches: f64) -> Self {
        Length {
            value: inches * 0.0254,
        }
    }

    /// Creates a new [Length] from the given value in `millimeters`.
    pub fn from_millimeters(millimeters: f64) -> Self {
        Length {
            value: millimeters * 0.001,
        }
    }

    /// Creates a new [Length] from the given value in `meters`.
    pub fn from_meters(meters: f64) -> Self {
        Length { value: meters }
    }

    /// Parses the given `length_with_unit` which is expected to be a numeric
    /// value with an optional unit and derives a new [Length] based on it.
    ///
    /// If no unit is given, inches are assumed as the unit of the parsed value.
    /// The supported units are defined by [LengthUnitSymbol] and are not case-sensitive.
    ///
    /// # Errors
    /// Returns a [ParseLengthError] if the numeric value is missing or invalid, or if the
    /// unit is not supported.
    ///
    /// # Examples
    /// ```
    /// use html_to_pdf_cli::model::Length;
    ///
    /// let length = Length::parse("2.54 cm")?;
    /// assert!((length.to_inches() - 1.0).abs() < 1e-9);
    ///
    /// assert!(Length::parse("10px").is_err());
    /// # Ok::<(), html_to_pdf_cli::model::ParseLengthError>(())
    /// ```
    pub fn parse(length_with_unit: &str) -> Result<Self, ParseLengthError> {
        let raw_numeric_value: String = length_with_unit
            .chars()
            .take_while(|c| is_valid_float_notation(*c))
            .collect();

        let unit: String = length_with_unit
            .chars()
            .skip_while(|c| is_valid_float_notation(*c) || c.is_whitespace())
            .collect();

        let numeric_value = raw_numeric_value
            .parse::<f64>()
            .map_err(|err| ParseLengthError {
                kind: ParseLengthErrorKind::Float(err),
            })?;

        if unit.is_empty() {
            return Ok(Length::from_inches(numeric_value));
        }

        let unit_symbol = unit.to_ascii_lowercase();
        match unit_symbol.as_str() {
            LengthUnitSymbol::CENTIMETER => Ok(Length::from_centimeters(numeric_value)),
            LengthUnitSymbol::DECIMETER => Ok(Length::from_decimeters(numeric_value)),
            LengthUnitSymbol::FOOT => Ok(Length::from_feet(numeric_value)),
            LengthUnitSymbol::INCH => Ok(Length::from_inches(numeric_value)),
            LengthUnitSymbol::METER => Ok(Length::from_meters(numeric_value)),
            LengthUnitSymbol::MILLIMETER => Ok(Length::from_millimeters(numeric_value)),
            _ => Err(ParseLengthError {
                kind: ParseLengthErrorKind::Unit(ParseUnitSymbolError::new(unit_symbol)),
            }),
        }
    }

    /// Converts this [Length] to inches.
    pub fn to_inches(self) -> f64 {
        self.value * 5000f64 / 127f64
    }
}

impl FromStr for Length {
    type Err = ParseLengthError;

    fn from_str(length_with_unit: &str) -> Result<Self, Self::Err> {
        Self::parse(length_with_unit)
    }
}

/// Defines common symbols for length units.
pub struct LengthUnitSymbol;

impl LengthUnitSymbol {
    /// Provides the symbol of the length unit centimeter.
    ///
    /// A centimeter is one hundredth of a meter.
    pub const CENTIMETER: &'static str = "cm";

    /// Provides the symbol of the length unit decimeter.
    ///
    /// A decimeter is one tenth of a meter.
    pub const DECIMETER: &'static str = "dm";

    /// Provides the symbol of the length unit foot.
    ///
    /// A foot is defined to be `0.3048` meters.
    pub const FOOT: &'static str = "ft";

    /// Provides the symbol of the length unit inch.
    ///
    /// An inch is defined to be `25.4` millimeters.
    pub const INCH: &'static str = "in";

    /// Provides the symbol of the length unit meter.
    ///
    /// The meter is the SI base unit for measuring length.
    pub const METER: &'static str = "m";

    /// Provides the symbol of the length unit millimeter.
    ///
    /// A millimeter is one thousandth of a meter.
    pub const MILLIMETER: &'static str = "mm";
}

/// Represents an [Error] that may occur while parsing a [Length] from
/// a [String].
#[derive(Debug)]
pub struct ParseLengthError {
    /// Stores the reason why the [Length] could not be parsed.
    kind: ParseLengthErrorKind,
}

impl Error for ParseLengthError {}

impl fmt::Display for ParseLengthError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self.kind {
            ParseLengthErrorKind::Float(parse_float_error) => {
                write!(f, "Failed to parse length value: {:?}", parse_float_error)
            }
            ParseLengthErrorKind::Unit(parse_unit_symbol_error) => write!(
                f,
                "Failed to parse length unit symbol: {:?}",
                parse_unit_symbol_error
            ),
        }
    }
}

/// The kind of error that caused a [ParseLengthError].
#[derive(Debug)]
enum ParseLengthErrorKind {
    /// The length value could not be parsed due to an invalid representation of a
    /// floating point number.
    Float(ParseFloatError),

    /// The length value could not be parsed, because of an invalid
    /// [LengthUnitSymbol].
    Unit(ParseUnitSymbolError),
}

/// An error that may occur while parsing a measurement unit symbol.
#[derive(Debug)]
struct ParseUnitSymbolError {
    /// Stores the unit symbol that caused the [ParseUnitSymbolError].
    unit_symbol: String,
}

impl Error for ParseUnitSymbolError {}

impl fmt::Display for ParseUnitSymbolError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Failed to parse unit symbol: \"{}\".", self.unit_symbol)
    }
}

impl ParseUnitSymbolError {
    /// Creates a new [ParseUnitSymbolError].
    pub fn new(unit_symbol: String) -> Self {
        ParseUnitSymbolError { unit_symbol }
    }
}

/// Checks if the given [char] may be part of a _valid notation_ for a
/// **floating point number**.
fn is_valid_float_notation(character: char) -> bool {
    character.is_ascii_digit()
        || character == '.'
        || character.eq_ignore_ascii_case(&'e')
        || character == '-'
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Asserts that `input` is parsed to the given length in `inches`.
    fn assert_inches(input: &str, inches: f64) {
        let actual = Length::parse(input).unwrap().to_inches();
        assert!(
            (actual - inches).abs() < 1e-9,
            "{input:?}: expected {inches}in, got {actual}in"
        );
    }

    #[test]
    fn all_units_are_supported() {
        assert_inches("25.4mm", 1.0);
        assert_inches("2.54cm", 1.0);
        assert_inches("0.254dm", 1.0);
        assert_inches("0.0254m", 1.0);
        assert_inches("1in", 1.0);
        assert_inches("1ft", 12.0);
    }

    #[test]
    fn missing_unit_means_inches() {
        assert_inches("2", 2.0);
    }

    #[test]
    fn whitespace_and_case_of_the_unit_are_ignored() {
        assert_inches("25.4 MM", 1.0);
    }

    #[test]
    fn invalid_lengths_are_rejected() {
        for input in ["", "cm", "1px", "1.2.3cm"] {
            assert!(
                Length::parse(input).is_err(),
                "{input:?} should be rejected"
            );
        }
    }
}
