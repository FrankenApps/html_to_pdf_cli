/// Represents a specific flavor of **Markdown**.
#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(feature = "cli", derive(clap::ValueEnum))]
pub enum MarkdownFlavor {
    /// The input is markdown which adheres to the
    /// [CommonMark specification](https://spec.commonmark.org/).
    #[default]
    CommonMark,

    /// The input is [Github Flavored Markdown](https://github.github.com/gfm/).
    GithubFlavored,
}
