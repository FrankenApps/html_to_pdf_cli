//! Contains helpers which are shared between the tests.

use std::{
    ffi::OsStr,
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::{Condvar, Mutex},
};

use flate2::read::ZlibDecoder;

/// The number of times the binary may still be started at the same time.
///
/// Many browsers running in parallel can slow each other down until they time out.
static AVAILABLE_RUNS: Mutex<usize> = Mutex::new(2);

/// Notifies waiting tests that the binary may be started again.
static RUN_FINISHED: Condvar = Condvar::new();

/// Gets the absolute path of a file in the `tests/samples` directory.
pub fn sample(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/samples")
        .join(path)
}

/// Runs the binary with the given `args` inside of the `directory`.
pub fn run<S: AsRef<OsStr>>(directory: &Path, args: &[S]) -> Output {
    let mut available_runs = RUN_FINISHED
        .wait_while(AVAILABLE_RUNS.lock().unwrap(), |runs| *runs == 0)
        .unwrap();
    *available_runs -= 1;
    drop(available_runs);

    let output = Command::new(env!("CARGO_BIN_EXE_html_to_pdf_cli"))
        .args(args)
        .current_dir(directory)
        .output();

    *AVAILABLE_RUNS.lock().unwrap() += 1;
    RUN_FINISHED.notify_one();

    output.expect("the binary should be executable")
}

/// Runs the binary like [run], but panics if it is not successful.
pub fn run_successfully<S: AsRef<OsStr>>(directory: &Path, args: &[S]) -> Output {
    let output = run(directory, args);
    assert!(output.status.success(), "{output:?}");
    output
}

/// Gets the sorted names of all files in the given `directory`.
pub fn file_names(directory: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// A PDF document that was created by a test.
pub struct Pdf(Vec<u8>);

impl Pdf {
    /// Reads the PDF document at the given `path`.
    pub fn read(path: &Path) -> Self {
        let data = fs::read(path).unwrap();
        assert!(data.starts_with(b"%PDF-"), "{path:?} is not a PDF document");
        Self(data)
    }

    /// Checks whether the uncompressed parts of the document contain the given `text`.
    pub fn contains(&self, text: &str) -> bool {
        String::from_utf8_lossy(&self.0).contains(text)
    }

    /// Gets the width and height of the first page rounded to millimeters.
    pub fn page_size(&self) -> (u32, u32) {
        let text = String::from_utf8_lossy(&self.0);
        let (_, media_box) = text.split_once("/MediaBox").expect("a page size");
        let (media_box, _) = media_box.split_once(']').unwrap();
        let values: Vec<f64> = media_box
            .trim_start_matches([' ', '['])
            .split_whitespace()
            .map(|value| value.parse().unwrap())
            .collect();

        // One point is 1/72 of an inch.
        let to_millimeters = |points: f64| (points / 72.0 * 25.4).round() as u32;
        (to_millimeters(values[2]), to_millimeters(values[3]))
    }

    /// Gets the drawing instructions of all pages.
    pub fn drawing_instructions(&self) -> String {
        let marker = b"stream\n";
        let instructions: String = self
            .0
            .windows(marker.len())
            .enumerate()
            .filter(|(_, window)| window == marker)
            .filter_map(|(index, _)| {
                let mut content = String::new();
                ZlibDecoder::new(&self.0[index + marker.len()..])
                    .read_to_string(&mut content)
                    .ok()?;
                Some(content)
            })
            // Only page contents contain text objects.
            .filter(|content| content.contains("\nBT\n"))
            .collect();

        assert!(!instructions.is_empty(), "the PDF document has no text");
        instructions
    }
}
