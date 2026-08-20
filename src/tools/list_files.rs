
use {
    grep_regex::RegexMatcherBuilder,
    ignore::WalkBuilder,
};
use grep_searcher::{BinaryDetection, SearcherBuilder, sinks::Lossy};
use std::time::{Duration, Instant};

const MAX_FILES: usize = 20;   // paths reported
const MAX_PER_FILE: u64 = 50;  // lines per file
const TIMEOUT: Duration = Duration::from_secs(8);

// https://burntsushi.net/ripgrep
// https://blog.mbrt.dev/posts/ripgrep/
// This is loosely based on ripgrep which uses a combination of grep and ignore crates 
pub fn list_files(pattern: &str) -> Result<String, Box<dyn std::error::Error>> {
    let terms: Vec<&str> = pattern.split_whitespace().collect();
    let matcher = RegexMatcherBuilder::new()
        .case_insensitive(true)
        .fixed_strings(true)
        .build_literals(&terms)?;

    let mut searcher = SearcherBuilder::new()
        .line_number(true)
        .binary_detection(BinaryDetection::quit(b'\x00')) // ignore binary files
        .build();

    let started = Instant::now();
    let mut results = String::new();

    for entry in WalkBuilder::new(".").build().flatten() {
        if results.lines().count() >= MAX_FILES || started.elapsed() > TIMEOUT {
            break;
        }
        if !entry.file_type().is_some_and(|ft| ft.is_file()) {
            continue;
        }
        let mut found = false;
        let _ = searcher.search_path(&matcher, entry.path(), Lossy(|_, _| {
            found = true;
            Ok(false) // one match is enough — we only want the path
        }));
        if found {
            results.push_str(&format!("{}\n", entry.path().display()));
        }
    }
    Ok(results)
}

/// Search the repo's code for a keyword. Returns matching file lines.
///
/// * pattern - The term to search for.
#[ollama_rs::function]
pub async fn list_files_ollama(pattern: String) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    // your sync list_files() returns a non-Send error, so fold it into the string
    Ok(list_files(&pattern).unwrap_or_else(|e| format!("search error: {e}")))
}