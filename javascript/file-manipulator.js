/**
 * JavaScript File Manipulator (Node.js)
 * Demonstrates basic file operations: open, read, write, and delete
 */

const fs = require("fs");
const path = require("path");

class FileManipulator {
  /**
   * Initialize FileManipulator with a file path
   * @param {string} filepath - Path to the file to manipulate
   */
  constructor(filepath) {
    this.filepath = filepath;
  }

  /**
   * Open a file (check if it exists and is readable)
   * @param {string} mode - 'r' for read, 'w' for write, 'a' for append
   * @returns {string} Status message
   */
  openFile(mode = "r") {
    try {
      if (mode === "r") {
        if (fs.existsSync(this.filepath)) {
          return `File ${this.filepath} opened in read mode`;
        } else {
          return `Error: File ${this.filepath} not found`;
        }
      }
      return `File ${this.filepath} opened in ${mode} mode`;
    } catch (error) {
      return `Error opening file: ${error.message}`;
    }
  }

  /**
   * Read entire file content
   * @returns {string} File content
   */
  readFile() {
    try {
      return fs.readFileSync(this.filepath, "utf-8");
    } catch (error) {
      return `Error reading file: ${error.message}`;
    }
  }

  /**
   * Read file content as array of lines
   * @returns {string[]} Array of lines
   */
  readLines() {
    try {
      const content = fs.readFileSync(this.filepath, "utf-8");
      return content.split("\n");
    } catch (error) {
      console.error(`Error reading file: ${error.message}`);
      return [];
    }
  }

  /**
   * Write content to file (overwrites existing content)
   * @param {string} content - Text content to write
   * @returns {boolean} True if successful
   */
  writeFile(content) {
    try {
      fs.writeFileSync(this.filepath, content, "utf-8");
      return true;
    } catch (error) {
      console.error(`Error writing to file: ${error.message}`);
      return false;
    }
  }

  /**
   * Append content to existing file
   * @param {string} content - Text content to append
   * @returns {boolean} True if successful
   */
  appendFile(content) {
    try {
      fs.appendFileSync(this.filepath, content, "utf-8");
      return true;
    } catch (error) {
      console.error(`Error appending to file: ${error.message}`);
      return false;
    }
  }

  /**
   * Delete the file
   * @returns {boolean} True if successful
   */
  deleteFile() {
    try {
      if (fs.existsSync(this.filepath)) {
        fs.unlinkSync(this.filepath);
        return true;
      } else {
        console.log(`File ${this.filepath} does not exist`);
        return false;
      }
    } catch (error) {
      console.error(`Error deleting file: ${error.message}`);
      return false;
    }
  }

  /**
   * Delete specific text from file content
   * @param {string} textToDelete - The text to remove from file
   * @returns {boolean} True if successful
   */
  deleteText(textToDelete) {
    try {
      let content = fs.readFileSync(this.filepath, "utf-8");
      const newContent = content.replace(new RegExp(textToDelete, "g"), "");
      fs.writeFileSync(this.filepath, newContent, "utf-8");
      return true;
    } catch (error) {
      console.error(`Error deleting text: ${error.message}`);
      return false;
    }
  }

  /**
   * Check if file exists
   * @returns {boolean} True if file exists
   */
  fileExists() {
    return fs.existsSync(this.filepath);
  }

  /**
   * Get file statistics (size, creation date, etc.)
   * @returns {object} File stats
   */
  getFileStats() {
    try {
      return fs.statSync(this.filepath);
    } catch (error) {
      console.error(`Error getting file stats: ${error.message}`);
      return null;
    }
  }
}

// Example usage
if (require.main === module) {
  const fm = new FileManipulator("sample.txt");

  // Write to file
  console.log("Writing to file...");
  fm.writeFile(
    "Hello, World!\nThis is a sample file.\nFile manipulation in JavaScript.",
  );

  // Read from file
  console.log("\nReading from file...");
  let content = fm.readFile();
  console.log(content);

  // Append to file
  console.log("\nAppending to file...");
  fm.appendFile("\nAdditional content appended.");
  content = fm.readFile();
  console.log(content);

  // Delete specific text
  console.log("\nDeleting specific text...");
  fm.deleteText("sample");
  content = fm.readFile();
  console.log(content);

  // Delete file
  console.log("\nDeleting file...");
  fm.deleteFile();
  console.log(`File exists: ${fm.fileExists()}`);
}

module.exports = FileManipulator;
