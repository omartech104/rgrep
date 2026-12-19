# rgrep

`rgrep` is a lightweight, command-line search utility (a mini `grep` clone) written in Rust. It allows you to search for text patterns across one or multiple files with support for case-insensitive searching.

## Features

- **Multi-file Search:** Search through one or multiple files in a single command.
- **Case-Insensitive Search:** Use the `-i` flag to perform case-insensitive matching.
- **Efficient I/O:** Uses buffered reading (`BufReader`) for optimal performance when reading files line by line.
- **Clean Error Handling:** Provides helpful error messages for missing arguments, non-existent files, or missing search patterns.

## Usage

Compile the program using `rustc`:

```bash
rustc main.rs
```

### Run with a Pattern and File:

```bash
./main <pattern> <file1> [file2 ...]
```

### Case-Insensitive Search:

```bash
./main -i <pattern> <file>
```

### Example:

```bash
./main -i "rust" log.txt
```

## Code Overview

- **`Config`**: Parses and validates command-line arguments, extracting the search pattern, target files, and optional flags (`-i`).
- **`grep`**: Iterates through buffered lines of a file reader and matches lines against the given pattern (sensitive or insensitive).
- **`grep_file`**: Opens target files safely and passes their readers to the grep matching function.
- **`main`**: Entry point that orchestrates argument parsing and file processing.
