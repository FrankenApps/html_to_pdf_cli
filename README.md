# html_to_pdf_cli

A command-line tool for converting **Markdown** and **HTML** documents to **PDF**. Documents are
rendered by Chromium, so the PDF looks the way it does in the browser. There is also a
[standalone version](#standalone-version), which does not need a browser.

```bash
html_to_pdf_cli -i document.md pdf --format A4
```

## Features

- **Markdown to PDF**: convert Markdown files in a single step.
- **HTML to PDF**: print HTML files with full support for modern CSS.
- **Markdown to HTML**: create complete HTML documents.
- **CommonMark and GitHub Flavored Markdown**: including tables, task lists, strikethrough,
  footnotes and autolinks.
- **Custom styling**: style Markdown documents with inline CSS or a stylesheet.
- **Self-contained output**: embed local images and the stylesheet directly into the HTML
  document.
- **Paper formats**: A0 to A6, Letter, Legal, Tabloid, Ledger, any custom size or the size of a
  CSS `@page` rule, in portrait or landscape orientation.
- **Margins**: set them for all sides at once or individually, in `mm`, `cm`, `dm`, `m`, `in` or
  `ft`.
- **Headers and footers**: use the default ones or HTML templates with page numbers, the date, the
  title and more.
- **Page ranges**: print only the pages you need.
- **Scaling and backgrounds**: scale the content, print background graphics or omit the default
  background.
- **No browser setup**: an installed Chrome, Chromium or Edge is used automatically. If there is
  none, a compatible Chromium build is downloaded.

## Installation

Rust 1.89 or later is required.

```bash
cargo install html_to_pdf_cli --features cli
```

The `cli` feature is required, because it is not enabled by default for users of the
[library](#using-the-library).

### Chromium

The browser for creating PDFs is chosen in this order:

1. The executable specified by `--chromium-path`.
2. The executable specified by the `CHROME` environment variable.
3. An installed version of Chrome, Chromium or Edge.
4. A portable Chromium build, which is downloaded on the first use and reused afterwards. It takes up
   several hundred megabytes of disk space.

To use a specific browser, specify the path of its executable:

```bash
html_to_pdf_cli -i document.md pdf --chromium-path "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
```

Chromium is not needed for converting Markdown to HTML.

### Standalone version

The `standalone` feature replaces Chromium by [Fulgur](https://github.com/fulgur-rs/fulgur), which is
based on [Blitz](https://github.com/DioxusLabs/blitz). This is useful if no browser can be installed,
e.g. in a container:

```bash
cargo install html_to_pdf_cli --features cli,standalone
```

Python 3 is required for compiling it, but not for running it. On Linux, fontconfig and at least one
font must be installed. On Debian and Ubuntu, these are the packages `libfontconfig1`,
`fonts-liberation` and `fonts-dejavu-core`.

The content of the PDF is the same, but it does **not look identical**: Expect different line and page
breaks. In addition, there are the following restrictions:

- The options `--chromium-path`, `--display-header-footer`, `--footer-template-file`,
  `--header-template-file`, `--page-ranges` and `--scale` are not supported and cause an error.
  `--omit-background` and `--timeout` have no effect.
- Scripts are not executed and nothing is loaded from the internet.
- Only GIF, JPEG, PNG and SVG images are supported. Images in stylesheets are not displayed.
- Stylesheets must be located in the directory of the HTML file or below.
- Wide content is cut off instead of scaling down the document.
- Chinese characters may require a font, e.g. `--css 'html { font-family: "Noto Serif CJK SC"; }'`.

## Usage

```text
html_to_pdf_cli --input <INPUT> [--output <OUTPUT>] [--css <CSS>] [--css-path <CSS_PATH>] <pdf|html> [OPTIONS]
```

The input, output and CSS options must be specified **before** the `pdf` or `html` subcommand. All
other options follow **after** it.

If no output is specified, the result is placed next to the input file. Existing files are
overwritten, except for the input file itself. When creating a PDF, files with the extension `.md` or
`.markdown` are treated as Markdown, and all other files as HTML.

### Examples

Convert GitHub Flavored Markdown to PDF:

```bash
html_to_pdf_cli -i document.md pdf --markdown-flavor github-flavored --format A4
```

Convert HTML to a PDF in landscape orientation, including background graphics:

```bash
html_to_pdf_cli -i page.html -o result.pdf pdf --format letter --orientation landscape --print-background-graphics
```

Apply a stylesheet:

```bash
html_to_pdf_cli -i document.md --css-path style.css pdf
```

Create a single HTML file which contains all local images:

```bash
html_to_pdf_cli -i document.md html --self-contained
```

Print the first three pages with custom margins (left, top, right, bottom):

```bash
html_to_pdf_cli -i document.md pdf --page-ranges 1-3 --margin 20mm,25mm,20mm,30mm
```

Add page numbers using a footer template:

```html
<!-- footer.html -->
<div style="width: 100%; font-size: 10px; text-align: center;">
  <span class="pageNumber"></span> / <span class="totalPages"></span>
</div>
```

```bash
html_to_pdf_cli -i document.md pdf --display-header-footer --footer-template-file footer.html
```

### Global options

| Option | Description |
|---|---|
| `-i`, `--input <INPUT>` | The file to convert. Required. |
| `-o`, `--output <OUTPUT>` | The path of the converted file. |
| `--css <CSS>` | CSS markup for styling a Markdown document. |
| `--css-path <CSS_PATH>` | The path to a stylesheet for a Markdown document. Takes precedence over `--css`. |

### Options of `pdf`

| Option | Description | Default |
|---|---|---|
| `--format <FORMAT>` | `a0` to `a6`, `ledger`, `legal`, `letter` or `tabloid`. | Letter |
| `--paper-width <LENGTH>`, `--paper-height <LENGTH>` | A custom paper size. Can not be combined with `--format`. | |
| `--use-css-page-size` | Uses the size of the CSS `@page` rule. Can not be combined with the options above. | |
| `--orientation <ORIENTATION>` | `portrait` or `landscape`. | `portrait` |
| `--margin <MARGIN>` | One value for all sides, two values for vertical and horizontal, or four values for left, top, right and bottom. | `2.5cm` |
| `--page-ranges <RANGES>` | The pages to print, e.g. `1-3, 7`. | All pages |
| `--scale <SCALE>` | The scale of the content from `0.1` to `2`. | `1` |
| `--print-background-graphics` | Prints background colors and images. | |
| `--omit-background` | Hides the default background of the browser, e.g. for pages with a dark color scheme. | |
| `--display-header-footer` | Shows a header and footer. | |
| `--header-template-file <FILE>`, `--footer-template-file <FILE>` | HTML templates for the header and footer. Require `--display-header-footer`. | |
| `--markdown-flavor <FLAVOR>` | `common-mark` or `github-flavored`. | `common-mark` |
| `--timeout <SECONDS>` | The time to wait for each step of the browser, e.g. loading or printing the document. | `60` |
| `--chromium-path <PATH>` | The Chromium executable to use. | [Detected](#chromium) |

Lengths without a unit are interpreted as inches.

Templates can contain elements with the classes `date`, `title`, `url`, `pageNumber` and `totalPages`,
into which the respective value is inserted. They must use inline styles and base64 encoded images.

### Options of `html`

| Option | Description | Default |
|---|---|---|
| `--markdown-flavor <FLAVOR>` | `common-mark` or `github-flavored`. | `common-mark` |
| `--self-contained` | Embeds local images and the stylesheet into the document. Links to other files are not changed. | |

Run `html_to_pdf_cli help pdf` or `html_to_pdf_cli help html` for more details.

## Using the library

The conversion can also be started from Rust code:

```bash
cargo add html_to_pdf_cli
```

See the [API documentation](https://docs.rs/html_to_pdf_cli) for an example.

## Limitations

- `--css` and `--css-path` are only supported for Markdown. Add the styles to the HTML file itself
  instead.
- Links to local files do not work on other computers. When converting Markdown to PDF, their relative
  path is displayed instead, so `[Notes](notes.md)` becomes "Notes (`notes.md`)".
- HTML markup inside of Markdown documents is displayed as text.
- Images from the internet are never embedded, not even with `--self-contained`.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT License ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/license/mit>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this
work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any
additional terms or conditions.
