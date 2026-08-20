

pub fn read_file(file_path: &str) -> Result<String, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(file_path)?;
    Ok(content)
}

/// Read a file from disk and return its contents.
///
/// * file_path - The path to the file to read.
#[ollama_rs::function]
pub async fn read_file_ollama(file_path: String) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    // your sync read_file() returns a non-Send error, so fold it into the string
    Ok(read_file(&file_path).unwrap_or_else(|e| format!("read_file error: {e}")))
}
