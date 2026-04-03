#![deny(missing_docs)]

//! Workspace entry point that warns when run directly.

/// Prints a warning explaining that a named workspace package should be run instead.
fn main() {
    eprintln!("This workspace contains multiple packages. Run a named package such as `cargo run -p bookstore-server`.");
}
