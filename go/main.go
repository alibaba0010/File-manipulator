package main

import (
	"bufio"
	"fmt"
	"io/ioutil"
	"os"
	"strings"
)

// FileManipulator handles file operations in Go
type FileManipulator struct {
	Filepath string
}

// NewFileManipulator creates a new FileManipulator instance
func NewFileManipulator(filepath string) *FileManipulator {
	return &FileManipulator{Filepath: filepath}
}

// OpenFile opens a file and returns a status message
func (fm *FileManipulator) OpenFile(mode string) string {
	file, err := os.Open(fm.Filepath)
	if err != nil {
		return fmt.Sprintf("Error opening file: %v", err)
	}
	defer file.Close()
	return fmt.Sprintf("File %s opened in %s mode", fm.Filepath, mode)
}

// ReadFile reads the entire file content
func (fm *FileManipulator) ReadFile() (string, error) {
	content, err := ioutil.ReadFile(fm.Filepath)
	if err != nil {
		return "", err
	}
	return string(content), nil
}

// ReadLines reads file content as a slice of lines
func (fm *FileManipulator) ReadLines() ([]string, error) {
	file, err := os.Open(fm.Filepath)
	if err != nil {
		return nil, err
	}
	defer file.Close()

	var lines []string
	scanner := bufio.NewScanner(file)
	for scanner.Scan() {
		lines = append(lines, scanner.Text())
	}

	if err := scanner.Err(); err != nil {
		return nil, err
	}

	return lines, nil
}

// WriteFile writes content to file (overwrites existing content)
func (fm *FileManipulator) WriteFile(content string) error {
	return ioutil.WriteFile(fm.Filepath, []byte(content), 0644)
}

// AppendFile appends content to existing file
func (fm *FileManipulator) AppendFile(content string) error {
	file, err := os.OpenFile(fm.Filepath, os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0644)
	if err != nil {
		return err
	}
	defer file.Close()

	_, err = file.WriteString(content)
	return err
}

// DeleteFile deletes the file
func (fm *FileManipulator) DeleteFile() error {
	if _, err := os.Stat(fm.Filepath); os.IsNotExist(err) {
		fmt.Printf("File %s does not exist\n", fm.Filepath)
		return err
	}

	return os.Remove(fm.Filepath)
}

// DeleteText removes specific text from file content
func (fm *FileManipulator) DeleteText(textToDelete string) error {
	content, err := ioutil.ReadFile(fm.Filepath)
	if err != nil {
		return err
	}

	// Remove the text
	newContent := strings.ReplaceAll(string(content), textToDelete, "")

	return ioutil.WriteFile(fm.Filepath, []byte(newContent), 0644)
}

// FileExists checks if file exists
func (fm *FileManipulator) FileExists() bool {
	_, err := os.Stat(fm.Filepath)
	return !os.IsNotExist(err)
}

// GetFileStats returns file statistics
func (fm *FileManipulator) GetFileStats() (os.FileInfo, error) {
	return os.Stat(fm.Filepath)
}

// Example usage
func main() {
	fm := NewFileManipulator("sample.txt")

	// Write to file
	fmt.Println("Writing to file...")
	err := fm.WriteFile("Hello, World!\nThis is a sample file.\nFile manipulation in Go.")
	if err != nil {
		fmt.Printf("Error writing: %v\n", err)
		return
	}

	// Read from file
	fmt.Println("\nReading from file...")
	content, err := fm.ReadFile()
	if err != nil {
		fmt.Printf("Error reading: %v\n", err)
		return
	}
	fmt.Println(content)

	// Append to file
	fmt.Println("\nAppending to file...")
	err = fm.AppendFile("\nAdditional content appended.")
	if err != nil {
		fmt.Printf("Error appending: %v\n", err)
		return
	}
	content, _ = fm.ReadFile()
	fmt.Println(content)

	// Delete specific text
	fmt.Println("\nDeleting specific text...")
	err = fm.DeleteText("sample")
	if err != nil {
		fmt.Printf("Error deleting text: %v\n", err)
		return
	}
	content, _ = fm.ReadFile()
	fmt.Println(content)

	// Delete file
	fmt.Println("\nDeleting file...")
	err = fm.DeleteFile()
	if err != nil {
		fmt.Printf("Error deleting file: %v\n", err)
		return
	}
	fmt.Printf("File exists: %v\n", fm.FileExists())
}
