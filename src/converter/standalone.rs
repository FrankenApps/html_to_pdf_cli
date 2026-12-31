use std::{fs, path::Path};

use base64::{Engine as _, engine::general_purpose};
use encoding_rs::{Encoding, UTF_8, WINDOWS_1252};
use fulgur::{asset::AssetBundle, config::PageSize};
use percent_encoding::percent_decode_str;
use url::Url;

use crate::{
    ConversionError,
    model::{Length, Orientation, PaperFormat, PdfOptions},
};

/// Hides all backgrounds, because browsers do not print them by default either.
const HIDE_BACKGROUNDS_CSS: &str = "*, *::before, *::after {
    background-color: transparent !important;
    background-image: none !important;
}";

/// Selects the same default fonts as Chromium.
///
/// * On Linux, the default serif font may be a monospace font depending on the installed fonts.
/// * On macOS, the license of the default monospace font does not allow embedding only the used
///   characters, so documents which use it can not be rendered. The size has to be reduced like
///   browsers do for the default monospace font.
///
/// The selectors have no specificity, so all styles of the document take precedence.
const DEFAULT_FONT_CSS: &str = if cfg!(target_os = "linux") {
    r#":where(html) { font-family: "Times New Roman", "Liberation Serif", serif; }"#
} else if cfg!(target_os = "macos") {
    r#":where(code, kbd, pre, samp, tt) {
    font-family: Menlo, "Courier New", monospace;
    font-size: 0.8125em;
}
:where(code, kbd, pre, samp, tt) :where(code, kbd, pre, samp, tt) { font-size: inherit; }"#
} else {
    ""
};

/// Converts the HTML file at the given `html_path` to a PDF document.
///
/// # Errors
/// Returns an error if the file can not be read, an option is not supported or if the document
/// can not be rendered.
pub(crate) fn convert_html_file_to_pdf(
    html_path: &Path,
    options: &PdfOptions,
) -> Result<Vec<u8>, ConversionError> {
    let read_error = |source| ConversionError::ReadInput {
        path: html_path.to_path_buf(),
        source,
    };
    let content = fs::read(html_path).map_err(read_error)?;
    // Resources may be located next to the target of a symbolic link.
    let path = fs::canonicalize(html_path).map_err(read_error)?;

    convert_html_to_pdf(&decode_html(&content), path.parent(), options)
}

/// Converts the given `html` to a PDF document.
///
/// Relative URLs refer to files in the `base_directory`.
///
/// # Errors
/// Returns an error if an option is not supported or if the document can not be rendered.
pub(crate) fn convert_html_to_pdf(
    html: &str,
    base_directory: Option<&Path>,
    options: &PdfOptions,
) -> Result<Vec<u8>, ConversionError> {
    check_options(options)?;

    let mut assets = AssetBundle::new();
    assets.add_css(default_page_css(options));
    assets.add_css(DEFAULT_FONT_CSS);
    if !options.print_background_graphics {
        assets.add_css(HIDE_BACKGROUNDS_CSS);
    }
    let html = expand_tabs(&bundle_images(html, base_directory, &mut assets));

    let mut engine = fulgur::Engine::builder().assets(assets);
    if let Some(directory) = base_directory {
        engine = engine.base_path(directory);
    }
    // An explicit page size takes precedence over the one of the CSS `@page` rule.
    if !options.use_css_page_size {
        engine = engine.page_size(page_size(options));
    } else if options.orientation == Orientation::Landscape {
        engine = engine.landscape(true);
    }

    let pdf = render(&engine.build(), &html)?;

    // Text is omitted without an error if there is no font. The document may also just not contain
    // any text, so this has to be verified.
    if !contains_font(&pdf)
        && !contains_font(&render(&fulgur::Engine::builder().build(), "<p>a</p>")?)
    {
        return Err(ConversionError::NoFonts);
    }

    Ok(pdf)
}

/// Renders the `html` document using the given `engine`.
///
/// # Errors
/// Returns an error if the document can not be rendered.
fn render(engine: &fulgur::Engine, html: &str) -> Result<Vec<u8>, ConversionError> {
    engine
        .render(html)
        .map_err(|err| ConversionError::Render(err.into()))
}

/// Checks whether a font is embedded in the given `pdf` document.
fn contains_font(pdf: &[u8]) -> bool {
    let key = b"/BaseFont";
    pdf.windows(key.len()).any(|window| window == key)
}

/// Checks that only supported `options` are used.
///
/// The options which only affect the browser itself are ignored.
///
/// # Errors
/// Returns an error if the document would look different than requested.
fn check_options(options: &PdfOptions) -> Result<(), ConversionError> {
    let unsupported_options = [
        ("chromium_path", options.chromium_path.is_some()),
        ("display_header_footer", options.display_header_footer),
        (
            "footer_template_file",
            options.footer_template_file.is_some(),
        ),
        (
            "header_template_file",
            options.header_template_file.is_some(),
        ),
        ("page_ranges", !options.page_ranges.is_empty()),
        ("scale", options.scale != 1.0),
    ];

    match unsupported_options.iter().find(|(_, is_used)| *is_used) {
        Some((option, _)) => Err(ConversionError::OptionNotSupported { option }),
        None => Ok(()),
    }
}

/// Creates a CSS rule with the size and margin that are used unless the document specifies them.
///
/// Chromium also prefers the margins of the document.
fn default_page_css(options: &PdfOptions) -> String {
    let PageSize { width, height } = page_size(&PdfOptions {
        orientation: Orientation::Portrait,
        ..Default::default()
    });
    let [top, right, bottom, left] = [
        options.margin.top,
        options.margin.right,
        options.margin.bottom,
        options.margin.left,
    ]
    .map(to_points);

    format!(
        "@page {{ size: {width}pt {height}pt; margin: {top}pt {right}pt {bottom}pt {left}pt; }}"
    )
}

/// Gets the size of a page including its margins.
fn page_size(options: &PdfOptions) -> PageSize {
    // This is also the default of Chromium.
    let (default_width, default_height) = PaperFormat::Letter.dimensions();
    // An explicit format takes precedence over a custom paper size.
    let (width, height) = match options.format {
        Some(format) => format.dimensions(),
        None => (
            options.paper_width.unwrap_or(default_width),
            options.paper_height.unwrap_or(default_height),
        ),
    };

    let (width, height) = match options.orientation {
        Orientation::Landscape => (height, width),
        Orientation::Portrait => (width, height),
    };
    PageSize {
        width: to_points(width),
        height: to_points(height),
    }
}

/// Converts the given `length` to points, which are the unit of length in PDF documents.
fn to_points(length: Length) -> f32 {
    (length.to_inches() * 72.0) as f32
}

/// Decodes the `content` of a HTML file.
///
/// The encoding is determined by the byte order mark or the `meta` element. Otherwise it is
/// UTF-8 or, if that is not possible, the default encoding of browsers.
fn decode_html(content: &[u8]) -> String {
    let encoding = declared_encoding(content).unwrap_or_else(|| {
        if std::str::from_utf8(content).is_ok() {
            UTF_8
        } else {
            WINDOWS_1252
        }
    });

    // A byte order mark takes precedence over the given encoding.
    encoding.decode(content).0.into_owned()
}

/// Gets the encoding that is declared by a `meta` element at the start of the `content`.
fn declared_encoding(content: &[u8]) -> Option<&'static Encoding> {
    // Browsers do not search the whole document either.
    let start = String::from_utf8_lossy(&content[..content.len().min(1024)]).to_ascii_lowercase();

    start.split("<meta").skip(1).find_map(|element| {
        let (attributes, _) = element.split_once('>')?;
        let (_, value) = attributes.split_once("charset")?;
        let label = value
            .trim_start()
            .strip_prefix('=')?
            .trim_start_matches(|c: char| c.is_whitespace() || c == '"' || c == '\'')
            .split(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | ';' | '/'))
            .next()?;
        let encoding = Encoding::for_label(label.as_bytes())?;

        // The declaration would not be readable if the document was encoded as UTF-16.
        Some(encoding.output_encoding())
    })
}

/// Replaces tabs in the text of the `html` document by spaces, because fulgur displays them as
/// missing characters.
///
/// This only makes a difference for preformatted text, as whitespace is collapsed otherwise.
fn expand_tabs(html: &str) -> String {
    /// The distance between two tab stops in browsers.
    const TAB_SIZE: usize = 8;

    let mut result = String::with_capacity(html.len());
    let mut remaining = html;
    let mut column = 0;

    while let Some(character) = remaining.chars().next() {
        // Tags and character references consist of multiple characters, but are not displayed as
        // such.
        let (length, width) = match character {
            '<' if remaining[1..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '/') => {
                (tag_end(remaining).unwrap_or(remaining.len()), 0)
            }
            '&' => match remaining.find(|c: char| c != '&' && c != '#' && !c.is_alphanumeric()) {
                Some(end) if remaining[end..].starts_with(';') => (end + 1, 1),
                _ => (1, 1),
            },
            '\t' => {
                let width = TAB_SIZE - column % TAB_SIZE;
                result.push_str(&" ".repeat(width));
                column += width;
                remaining = &remaining[1..];
                continue;
            }
            _ => (character.len_utf8(), 1),
        };

        let (text, rest) = remaining.split_at(length);
        result.push_str(text);
        remaining = rest;
        column = if character == '\n' { 0 } else { column + width };
    }

    result
}

/// Adds all images of the `html` document to the `assets` and returns the adapted document.
///
/// This is necessary because fulgur neither loads images itself nor supports data-URIs. SVG
/// images are only supported as part of the document.
///
/// A warning is printed for each image that can not be displayed.
fn bundle_images(html: &str, base_directory: Option<&Path>, assets: &mut AssetBundle) -> String {
    let mut result = String::with_capacity(html.len());
    let mut remaining = html;
    let mut image_count = 0;

    while let Some((start, tag)) = find_image_tag(remaining) {
        let end = start + tag.len();
        result.push_str(&remaining[..start]);
        remaining = &remaining[end..];

        let attributes = parse_attributes(&tag["<img".len()..]);
        let source = attributes
            .iter()
            .find(|(name, _)| name == "src")
            .map(|(_, source)| unescape_html(source));
        let Some(source) = source.filter(|source| !source.trim().is_empty()) else {
            result.push_str(tag);
            continue;
        };

        let new_tag = match load_image(source.trim(), base_directory) {
            Ok(Image::Raster(data)) => {
                let name = format!("bundled-image-{image_count}");
                image_count += 1;
                assets.add_image(&name, data);
                let attributes: Vec<_> = attributes
                    .iter()
                    .map(|(name, value)| (name.as_str(), *value))
                    .filter(|(name, _)| *name != "src")
                    .chain([("src", name.as_str())])
                    .collect();
                write_tag("img", &attributes)
            }
            Ok(Image::Svg(markup)) => inline_svg(&markup, &attributes),
            Err(reason) => {
                eprintln!("WARNING: {reason}");
                tag.to_string()
            }
        };
        result.push_str(&new_tag);
    }

    result.push_str(remaining);
    result
}

/// An image that can be displayed.
#[derive(Debug, PartialEq)]
enum Image {
    /// The content of a GIF, JPEG or PNG file.
    Raster(Vec<u8>),

    /// The markup of a SVG document starting with the `svg` element.
    Svg(String),
}

/// Loads the image to which the given `source` refers.
///
/// # Errors
/// Returns a description of the problem if the image can not be read or displayed.
fn load_image(source: &str, base_directory: Option<&Path>) -> Result<Image, String> {
    let is_data_uri = source
        .get(..5)
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("data:"));
    // Data-URIs may be very long.
    let name = if is_data_uri {
        "embedded image".to_string()
    } else {
        format!("image {source:?}")
    };

    let data = if is_data_uri {
        decode_data_uri(source).ok_or_else(|| format!("The {name} is invalid."))?
    } else {
        let base_url = base_directory.and_then(|path| Url::from_directory_path(path).ok());
        let url = Url::options()
            .base_url(base_url.as_ref())
            .parse(source)
            .map_err(|err| format!("The URL of the {name} is invalid: {err}"))?;
        if url.scheme() != "file" {
            return Err(format!(
                "The {name} is not displayed, because only local images are supported."
            ));
        }

        let path = url
            .to_file_path()
            .map_err(|_| format!("The URL of the {name} is invalid."))?;
        fs::read(path).map_err(|err| format!("The {name} could not be read: {err}"))?
    };

    if [&b"\x89PNG"[..], b"\xFF\xD8\xFF", b"GIF8"]
        .iter()
        .any(|signature| data.starts_with(signature))
    {
        return Ok(Image::Raster(data));
    }

    String::from_utf8(data)
        .ok()
        .and_then(|markup| Some(Image::Svg(markup[markup.find("<svg")?..].to_string())))
        .ok_or_else(|| {
            format!(
                "The {name} is not displayed, because only GIF, JPEG, PNG and SVG are supported."
            )
        })
}

/// Decodes the content of the given data-URI.
fn decode_data_uri(uri: &str) -> Option<Vec<u8>> {
    let (header, data) = uri.split_once(',')?;
    // Fragments refer to a part of the image.
    let data = data.split('#').next().unwrap_or_default();
    let mut data: Vec<u8> = percent_decode_str(data).collect();

    if header.to_ascii_lowercase().ends_with(";base64") {
        data.retain(|byte| !byte.is_ascii_whitespace());
        general_purpose::STANDARD.decode(data).ok()
    } else {
        Some(data)
    }
}

/// Creates a `svg` element from the `markup` of an image and the `attributes` of its `img`
/// element, which take precedence.
fn inline_svg(markup: &str, attributes: &[(String, &str)]) -> String {
    let (tag, content) = markup.split_at(tag_end(markup).unwrap_or(markup.len()));
    let svg_attributes = parse_attributes(&tag["<svg".len()..]);

    let mut merged_attributes: Vec<(&str, &str)> = attributes
        .iter()
        .filter_map(|(name, value)| match name.as_str() {
            "alt" => Some(("aria-label", *value)),
            "class" | "height" | "id" | "style" | "title" | "width" => Some((name, *value)),
            _ => None,
        })
        .collect();
    for (name, value) in &svg_attributes {
        if !merged_attributes.iter().any(|(other, _)| other == name) {
            merged_attributes.push((name, value));
        }
    }

    let end = if tag.ends_with("/>") { "</svg>" } else { "" };
    write_tag("svg", &merged_attributes) + end + content
}

/// Creates the start tag of an element with the given `attributes`.
///
/// The values must already be escaped except for quotes.
fn write_tag(name: &str, attributes: &[(&str, &str)]) -> String {
    let attributes: String = attributes
        .iter()
        .map(|(name, value)| format!(r#" {name}="{}""#, value.replace('"', "&quot;")))
        .collect();

    format!("<{name}{attributes}>")
}

/// Finds the first `img` tag in the given `html` and returns its position and markup.
fn find_image_tag(html: &str) -> Option<(usize, &str)> {
    let mut offset = 0;
    loop {
        let start = offset + html[offset..].find('<')?;
        offset = start + 1;

        let tag = &html[start..];
        let is_image = tag
            .get(..4)
            .is_some_and(|name| name.eq_ignore_ascii_case("<img"))
            && tag[4..].starts_with(|c: char| c.is_ascii_whitespace() || c == '/');
        if !is_image {
            continue;
        }

        return Some((start, &tag[..tag_end(tag)?]));
    }
}

/// Gets the position after the end of the tag at the start of the given `markup`.
fn tag_end(markup: &str) -> Option<usize> {
    // The value of an attribute may contain a `>` as well.
    let mut quote = None;
    for (index, character) in markup.char_indices() {
        match (quote, character) {
            (None, '>') => return Some(index + 1),
            (None, '"' | '\'') => quote = Some(character),
            (Some(current), _) if current == character => quote = None,
            _ => {}
        }
    }
    None
}

/// Parses the attributes at the start of the given `markup` up to the end of the tag.
///
/// The names are converted to lowercase and the values are not unescaped. If there are multiple
/// attributes with the same name, only the first one is returned.
fn parse_attributes(markup: &str) -> Vec<(String, &str)> {
    let is_separator = |c: char| c.is_ascii_whitespace() || c == '/';
    let mut attributes: Vec<(String, &str)> = Vec::new();
    let mut remaining = markup.trim_start_matches(is_separator);

    while !remaining.is_empty() && !remaining.starts_with('>') {
        let name_end = remaining
            .find(|c: char| is_separator(c) || c == '=' || c == '>')
            .unwrap_or(remaining.len());
        let name = remaining[..name_end].to_ascii_lowercase();
        remaining = remaining[name_end..].trim_start();

        let mut value = "";
        if let Some(after_equals) = remaining.strip_prefix('=') {
            let after_equals = after_equals.trim_start();
            (value, remaining) = match after_equals.chars().next() {
                Some(quote @ ('"' | '\'')) => after_equals[1..]
                    .split_once(quote)
                    .unwrap_or((&after_equals[1..], "")),
                _ => after_equals.split_at(
                    after_equals
                        .find(|c: char| c.is_ascii_whitespace() || c == '>')
                        .unwrap_or(after_equals.len()),
                ),
            };
        }

        if !attributes.iter().any(|(other, _)| *other == name) {
            attributes.push((name, value));
        }
        remaining = remaining.trim_start_matches(is_separator);
    }

    attributes
}

/// Replaces the character references which are commonly used in attribute values.
fn unescape_html(text: &str) -> String {
    text.replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        // This has to be the last one, because the result may look like another reference.
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Margin;

    /// The start of a PNG file.
    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

    /// Adapts the images of the `html` document and returns the result with the bundled files.
    fn bundle(html: &str, base_directory: Option<&Path>) -> (String, AssetBundle) {
        let mut assets = AssetBundle::new();
        let html = bundle_images(html, base_directory, &mut assets);
        (html, assets)
    }

    #[test]
    fn unsupported_options_are_an_error() {
        let is_supported = |options: PdfOptions| check_options(&options).is_ok();

        assert!(is_supported(PdfOptions::default()));
        assert!(!is_supported(PdfOptions {
            chromium_path: Some("chrome".into()),
            ..Default::default()
        }));
        assert!(!is_supported(PdfOptions {
            display_header_footer: true,
            ..Default::default()
        }));
        assert!(!is_supported(PdfOptions {
            page_ranges: "1".to_string(),
            ..Default::default()
        }));
        assert!(!is_supported(PdfOptions {
            scale: 0.5,
            ..Default::default()
        }));
    }

    #[test]
    fn documents_without_text_are_supported() {
        let convert = |html| convert_html_to_pdf(html, None, &PdfOptions::default()).unwrap();

        assert!(contains_font(&convert("<p>a</p>")));
        assert!(!contains_font(&convert("<hr>")));
    }

    #[test]
    fn page_size_depends_on_the_options() {
        let size = |options| {
            let PageSize { width, height } = page_size(&options);
            (width.round(), height.round())
        };

        assert_eq!(size(PdfOptions::default()), (612.0, 792.0));
        assert_eq!(
            size(PdfOptions {
                format: Some(PaperFormat::A4),
                orientation: Orientation::Landscape,
                ..Default::default()
            }),
            (842.0, 595.0)
        );
        assert_eq!(
            size(PdfOptions {
                paper_width: Some(Length::from_inches(1.0)),
                paper_height: Some(Length::from_inches(2.0)),
                ..Default::default()
            }),
            (72.0, 144.0)
        );
    }

    #[test]
    fn margins_are_used_for_each_side() {
        let [left, top, right, bottom] = [1.0, 2.0, 3.0, 4.0].map(Length::from_inches);
        let css = default_page_css(&PdfOptions {
            margin: Margin::from_ltrb(left, top, right, bottom),
            ..Default::default()
        });

        assert!(css.contains("size: 612pt 792pt"), "{css}");
        assert!(css.contains("margin: 144pt 216pt 288pt 72pt"), "{css}");
    }

    #[test]
    fn encoding_of_the_document_is_detected() {
        let latin1 = b"Gr\xF6\xDFe";

        assert_eq!(decode_html("Gr\u{f6}\u{df}e".as_bytes()), "Gr\u{f6}\u{df}e");
        assert_eq!(decode_html(b"\xEF\xBB\xBFa"), "a");
        assert_eq!(decode_html(b"\xFF\xFEa\0"), "a");
        assert_eq!(decode_html(latin1), "Gr\u{f6}\u{df}e");

        for meta in [
            r#"<meta charset="iso-8859-2">"#,
            "<META charset = iso-8859-2 />",
            r#"<meta name="a"><meta http-equiv="Content-Type" content="text/html; charset=iso-8859-2">"#,
        ] {
            let html = [meta.as_bytes(), b"\xB1"].concat();
            assert!(decode_html(&html).ends_with('\u{105}'), "{meta}");
        }
    }

    #[test]
    fn tabs_are_replaced_by_spaces() {
        for (html, expected) in [
            ("<pre>\ta\n\tb</pre>", "<pre>        a\n        b</pre>"),
            ("ab\tc\td", "ab      c       d"),
            ("&lt;\u{e4}\ta", "&lt;\u{e4}      a"),
            ("a & b\tc", "a & b   c"),
            ("1 < 2\t3", "1 < 2   3"),
            ("<a\thref='>\t'>\t", "<a\thref='>\t'>        "),
            ("<a\t", "<a\t"),
        ] {
            assert_eq!(expand_tabs(html), expected);
        }
    }

    #[test]
    fn local_images_are_bundled() {
        let directory = tempfile::tempdir().unwrap();
        fs::write(directory.path().join("a b.png"), PNG).unwrap();

        let (html, assets) = bundle(
            r#"<p>x</p><IMG alt="1 > 0" src="a%20b.png" width=5><p>y</p>"#,
            Some(directory.path()),
        );
        assert_eq!(
            html,
            r#"<p>x</p><img alt="1 > 0" width="5" src="bundled-image-0"><p>y</p>"#
        );
        assert_eq!(**assets.get_image("bundled-image-0").unwrap(), PNG);
    }

    #[test]
    fn data_uris_are_decoded() {
        let uri = format!(
            "data:image/png;base64,{}#a",
            general_purpose::STANDARD.encode(PNG)
        );
        assert_eq!(load_image(&uri, None), Ok(Image::Raster(PNG.to_vec())));
        assert_eq!(
            load_image("data:image/svg+xml,%3Csvg/%3E", None),
            Ok(Image::Svg("<svg/>".to_string()))
        );
        assert!(load_image("data:image/png;base64,?", None).is_err());
    }

    #[test]
    fn svg_images_become_part_of_the_document() {
        let (html, assets) = bundle(
            r#"<img src='data:image/svg+xml,<?xml version="1.0"?><svg viewBox="0 0 1 1" width="9"><g/></svg>' alt='"&amp;' onload="a" width="5">"#,
            None,
        );
        assert_eq!(
            html,
            r#"<svg aria-label="&quot;&amp;" width="5" viewbox="0 0 1 1"><g/></svg>"#
        );
        let (html, _) = bundle("<img src='data:image/svg+xml,<svg/>'>", None);
        assert_eq!(html, "<svg></svg>");
        assert!(assets.images.is_empty());
    }

    #[test]
    fn unavailable_images_are_not_changed() {
        let directory = tempfile::tempdir().unwrap();
        fs::write(directory.path().join("a.webp"), "RIFF").unwrap();

        for html in [
            "<img>",
            r#"<img src="">"#,
            r#"<img src="https://example.com/a.png">"#,
            r#"<img src="missing.png">"#,
            r#"<img src="a.webp">"#,
            r#"<img src="missing.png"#,
            "<imgx src=a> 1 < 2 <",
        ] {
            let (result, assets) = bundle(html, Some(directory.path()));
            assert_eq!(result, html);
            assert!(assets.images.is_empty());
        }
    }
}
