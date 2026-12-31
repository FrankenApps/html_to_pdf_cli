# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres
to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-12-31

### Added

- The `standalone` feature, which creates PDF documents using
  [Fulgur](https://github.com/fulgur-rs/fulgur) instead of Chromium. No browser is required, but the
  documents look different and not all options are supported. See the
  [README](README.md#standalone-version) for details.
- The variants `NoFonts`, `OptionNotSupported` and `Render` of `ConversionError`, which only occur if the
  `standalone` feature is enabled.

## [0.1.0] - 2026-12-28

Initial release.

[0.2.0]: https://github.com/FrankenApps/html_to_pdf_cli/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/FrankenApps/html_to_pdf_cli/releases/tag/v0.1.0
