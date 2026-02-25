use std::fs;
use std::fs::File;
use std::fs::OpenOptions;
use std::io::{self, Read, Write, BufRead, BufReader};
use std::path::Path;

/// FileManipulator handles file operations in Rust
pub struct FileManipulator {
    filepath: String,
}

impl FileManipulator {
    /// Create a new FileManipulator instance
    pub fn new(filepath: &str) -> Self {
        FileManipulator {
            filepath: filepath.to_string(),
        }
    }

    /// Open a file and return a status message
    pub fn open_file(&self, mode: &str) -> Result<String, String> {
        match File::open(&self.filepath) {
            Ok(_) => Ok(format!("File {} opened in {} mode", self.filepath, mode)),
            Err(err) => Err(format!("Error opening file: {}", err)),
        }
    }

    /// Read the entire file content
    pub fn read_file(&self) -> Result<String, String> {
        match fs::read_to_string(&self.filepath) {
            Ok(content) => Ok(content),
            Err(err) => Err(format!("Error reading file: {}", err)),
        }
    }

    /// Read file content as a vector of lines
    pub fn read_lines(&self) -> Result<Vec<String>, String> {
        match File::open(&self.filepath) {
            Ok(file) => {
                let reader = BufReader::new(file);
                let lines: Vec<String> = reader
                    .lines()
                    .map(|line| line.unwrap_or_else(|_| String::new()))
                    .collect();
                Ok(lines)
            }
            Err(err) => Err(format!("Error reading file: {}", err)),
        }
    }

    /// Write content to file (overwrites existing content)
    pub fn write_file(&self, content: &str) -> Result<(), String> {
        match fs::write(&self.filepath, content) {
            Ok(_) => Ok(()),
            Err(err) => Err(format!("Error writing to file: {}", err)),
        }
    }

    /// Append content to existing file
    pub fn append_file(&self, content: &str) -> Result<(), String> {
        match OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.filepath)
        {
            Ok(mut file) => match writeln!(file, "{}", content) {
                Ok(_) => Ok(()),
                Err(err) => Err(format!("Error appending to file: {}", err)),
            },
            Err(err) => Err(format!("Error opening file: {}", err)),
        }
    }

    /// Delete the file
    pub fn delete_file(&self) -> Result<(), String> {
        if Path::new(&self.filepath).exists() {
            match fs::remove_file(&self.filepath) {
                Ok(_) => Ok(()),
                Err(err) => Err(format!("Error deleting file: {}", err)),
            }
        } else {
            Err(format!("File {} does not exist", self.filepath))
        }
    }

    /// Delete specific text from file content
    pub fn delete_text(&self, text_to_delete: &str) -> Result<(), String> {
        match self.read_file() {
            Ok(content) => {
                let new_content = content.replace(text_to_delete, "");
                self.write_file(&new_content)
            }
            Err(err) => Err(err),
        }
    }

    /// Check if file exists
    pub fn file_exists(&self) -> bool {
        Path::new(&self.filepath).exists()
    }

    /// Get file metadata
    pub fn get_file_stats(&self) -> Result<fs::Metadata, String> {
        match fs::metadata(&self.filepath) {
            Ok(metadata) => Ok(metadata),
            Err(err) => Err(format!("Error getting file stats: {}", err)),
        }
    }
}

// Example usage
fn main() {
    let fm = FileManipulator::new("sample.txt");

    // Write to file
    println!("Writing to file...");
    match fm.write_file("Hello, World!\nThis is a sample file.\nFile manipulation in Rust.") {
        Ok(_) => println!("Write successful"),
        Err(err) => println!("{}", err),
    }

    // Read from file
    println!("\nReading from file...");
    match fm.read_file() {
        Ok(content) => println!("{}", content),
        Err(err) => println!("{}", err),
    }

    // Append to file
    println!("\nAppending to file...");
    match fm.append_file("Additional content appended.") {
        Ok(_) => println!("Append successful"),
        Err(err) => println!("{}", err),
    }

    match fm.read_file() {
        Ok(content) => println!("{}", content),
        Err(err) => println!("{}", err),
    }

    // Delete specific text
    println!("\nDeleting specific text...");
    match fm.delete_text("sample") {
        Ok(_) => println!("Delete text successful"),
        Err(err) => println!("{}", err),
    }

    match fm.read_file() {
        Ok(content) => println!("{}", content),
        Err(err) => println!("{}", err),
    }

    // Delete file
    println!("\nDeleting file...");
    match fm.delete_file() {
        Ok(_) => println!("File deleted"),
        Err(err) => println!("{}", err),
    }
    println!("File exists: {}", fm.file_exists());
}
