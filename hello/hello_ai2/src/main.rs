use std::io::{self, Write};

fn main() {
    let mut name = String::new();

    print!("Hello, please enter your name: ");
    io::stdout().flush().expect("failed to flush stdout");

    io::stdin()
        .read_line(&mut name)
        .expect("failed to read name");

    let name = name.trim();
    println!("Hello {name}");
}
