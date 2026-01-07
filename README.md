# 🔎 Rust Search (Grep Clone)

A high-performance, command-line search tool inspired by `grep`, built with Rust.
Focuses on speed and user experience with colored output and efficient file streaming using buffered readers.

## 🚀 Features

- **Blazing Fast**: Uses `BufReader` to handle large files efficiently without loading them entirely into memory.
- **Colored Output**: Visual highlighting for line numbers and matched patterns.
- **Error Handling**: Context-aware error messages using `anyhow`.

## 🛠️ Usage

```bash
cargo run -- <PATTERN> <FILE_PATH>
Example
Search for "error" in a log file:

Bash

cargo run -- "error" application.log
📂 Code Highlights
std::io::BufReader: Minimizes system calls for better I/O performance.

clap: Robust argument parsing.

colored: ANSI terminal coloring for better readability.

Built with ❤️ in Rust.