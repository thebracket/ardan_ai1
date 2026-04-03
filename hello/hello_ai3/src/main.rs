use std::io::{self, Write};

fn main() {
    let mut stdout = io::stdout();

    if let Err(err) = write!(stdout, "Hello, please enter your name:") {
        eprintln!("Failed to write prompt: {err}");
        return;
    }

    if let Err(err) = stdout.flush() {
        eprintln!("Failed to flush prompt: {err}");
        return;
    }

    let mut name = String::new();

    match io::stdin().read_line(&mut name) {
        Ok(_) => {
            let name = name.trim_end();
            println!("Hello {name}");
        }
        Err(err) => {
            eprintln!("Failed to read name: {err}");
        }
    }
}
