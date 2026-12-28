/// Represents the two possible paper orientations.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "cli", derive(clap::ValueEnum))]
pub enum Orientation {
    /// The landscape orientation (e.g. width is larger than height).
    Landscape,

    /// The portrait orientation (e.g. height is larger than width).
    #[default]
    Portrait,
}
