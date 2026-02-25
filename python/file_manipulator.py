"""
Python File Manipulator
Demonstrates basic file operations: open, read, write, and delete
"""

import os
from pathlib import Path


class FileManipulator:
    """A class to handle file operations in Python"""
    
    def __init__(self, filepath: str):
        """
        Initialize FileManipulator with a file path
        
        Args:
            filepath: Path to the file to manipulate
        """
        self.filepath = filepath
    
    def open_file(self, mode: str = 'r') -> str:
        """
        Open and return file content if mode is 'r', or open for writing
        
        Args:
            mode: 'r' for read, 'w' for write, 'a' for append
            
        Returns:
            File content if reading, otherwise None
            
        Raises:
            FileNotFoundError: If file doesn't exist when reading
            IOError: If file cannot be opened
        """
        try:
            if mode == 'r':
                with open(self.filepath, mode) as file:
                    return file.read()
            else:
                # For write/append, we just ensure the file is ready
                return f"File {self.filepath} opened in {mode} mode"
        except FileNotFoundError:
            return f"Error: File {self.filepath} not found"
        except IOError as e:
            return f"Error opening file: {e}"
    
    def read_file(self) -> str:
        """
        Read the entire file content
        
        Returns:
            File content as string
        """
        try:
            with open(self.filepath, 'r') as file:
                return file.read()
        except FileNotFoundError:
            return f"Error: File {self.filepath} not found"
        except IOError as e:
            return f"Error reading file: {e}"
    
    def read_lines(self) -> list:
        """
        Read file content as list of lines
        
        Returns:
            List of lines from the file
        """
        try:
            with open(self.filepath, 'r') as file:
                return file.readlines()
        except FileNotFoundError:
            return []
        except IOError as e:
            print(f"Error reading file: {e}")
            return []
    
    def write_file(self, content: str) -> bool:
        """
        Write content to file (overwrites existing content)
        
        Args:
            content: Text content to write
            
        Returns:
            True if successful, False otherwise
        """
        try:
            with open(self.filepath, 'w') as file:
                file.write(content)
            return True
        except IOError as e:
            print(f"Error writing to file: {e}")
            return False
    
    def append_file(self, content: str) -> bool:
        """
        Append content to existing file
        
        Args:
            content: Text content to append
            
        Returns:
            True if successful, False otherwise
        """
        try:
            with open(self.filepath, 'a') as file:
                file.write(content)
            return True
        except IOError as e:
            print(f"Error appending to file: {e}")
            return False
    
    def delete_file(self) -> bool:
        """
        Delete the file
        
        Returns:
            True if successful, False otherwise
        """
        try:
            if os.path.exists(self.filepath):
                os.remove(self.filepath)
                return True
            else:
                print(f"File {self.filepath} does not exist")
                return False
        except OSError as e:
            print(f"Error deleting file: {e}")
            return False
    
    def delete_text(self, text_to_delete: str) -> bool:
        """
        Delete specific text from file content
        
        Args:
            text_to_delete: The text to remove from file
            
        Returns:
            True if successful, False otherwise
        """
        try:
            with open(self.filepath, 'r') as file:
                content = file.read()
            
            # Remove the text
            new_content = content.replace(text_to_delete, '')
            
            with open(self.filepath, 'w') as file:
                file.write(new_content)
            
            return True
        except IOError as e:
            print(f"Error deleting text: {e}")
            return False
    
    def file_exists(self) -> bool:
        """
        Check if file exists
        
        Returns:
            True if file exists, False otherwise
        """
        return os.path.exists(self.filepath)


# Example usage
if __name__ == "__main__":
    # Create file manipulator instance
    fm = FileManipulator("sample.txt")
    
    # Write to file
    print("Writing to file...")
    fm.write_file("Hello, World!\nThis is a sample file.\nFile manipulation in Python.")
    
    # Read from file
    print("\nReading from file...")
    content = fm.read_file()
    print(content)
    
    # Append to file
    print("\nAppending to file...")
    fm.append_file("\nAdditional content appended.")
    print(fm.read_file())
    
    # Delete specific text
    print("\nDeleting specific text...")
    fm.delete_text("sample")
    print(fm.read_file())
    
    # Delete file
    print("\nDeleting file...")
    fm.delete_file()
    print(f"File exists: {fm.file_exists()}")
