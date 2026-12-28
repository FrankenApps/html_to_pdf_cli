use crate::model::Length;

/// Represents different standardized paper formats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "cli", derive(clap::ValueEnum))]
pub enum PaperFormat {
    /// The A0 format as specified in ISO 216 (841mm x 1189mm).
    A0,

    /// The A1 format as specified in ISO 216 (594mm x 841mm).
    A1,

    /// The A2 format as specified in ISO 216 (420mm x 594mm).
    A2,

    /// The A3 format as specified in ISO 216 (297mm x 420mm).
    A3,

    /// The A4 format as specified in ISO 216 (210mm x 297mm).
    A4,

    /// The A5 format as specified in ISO 216 (148mm x 210mm).
    A5,

    /// The A6 format as specified in ISO 216 (105mm x 148mm).
    A6,

    /// The ledger format which is equal to the tabloid format in landscape orientation (17in x 11in).
    Ledger,

    /// The legal format (8.5in x 14in).
    Legal,

    /// The letter format (8.5in x 11in).
    Letter,

    /// The tabloid format (11in x 17in).
    Tabloid,
}

impl PaperFormat {
    /// Gets the width and height of this [PaperFormat] (in that order).
    ///
    /// # Examples
    /// ```
    /// use html_to_pdf_cli::model::PaperFormat;
    ///
    /// let (width, height) = PaperFormat::Letter.dimensions();
    /// assert!((width.to_inches() - 8.5).abs() < 1e-9);
    /// assert!((height.to_inches() - 11.0).abs() < 1e-9);
    /// ```
    pub fn dimensions(self) -> (Length, Length) {
        let millimeters = |width, height| {
            (
                Length::from_millimeters(width),
                Length::from_millimeters(height),
            )
        };
        let inches = |width, height| (Length::from_inches(width), Length::from_inches(height));

        match self {
            PaperFormat::A0 => millimeters(841.0, 1189.0),
            PaperFormat::A1 => millimeters(594.0, 841.0),
            PaperFormat::A2 => millimeters(420.0, 594.0),
            PaperFormat::A3 => millimeters(297.0, 420.0),
            PaperFormat::A4 => millimeters(210.0, 297.0),
            PaperFormat::A5 => millimeters(148.0, 210.0),
            PaperFormat::A6 => millimeters(105.0, 148.0),
            PaperFormat::Ledger => inches(17.0, 11.0),
            PaperFormat::Legal => inches(8.5, 14.0),
            PaperFormat::Letter => inches(8.5, 11.0),
            PaperFormat::Tabloid => inches(11.0, 17.0),
        }
    }
}
