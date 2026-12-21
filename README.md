# md-pathcheck

Find broken relative links and images in a Markdown file offline.

## Try a failing example

With Rust and Cargo installed, run these commands from the repository root.

```sh
cargo test --locked
cargo run --locked -- demo.md
```

The sample intentionally reports `Line 2: missing or outside root` and exits with code 1. Replace the sample paths with your own files.

Checks simple inline links and images, one line at a time. Run from the project root. Paths must resolve inside that root. Skips URLs, absolute paths, anchors and triple-backtick blocks. Titles, nested parentheses, escapes, percent encoding and reference links are unsupported. Use trusted local projects only.

Inputs must be UTF-8 and at most 4 MiB each. Exit codes are 0 for success, 1 for findings and 2 for input errors. No external crates or network requests are required.

