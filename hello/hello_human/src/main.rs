use std::io::stdin;

fn main() {
    println!("Hello, please enter your name:");
    let mut name = String::new();
    if stdin().read_line(&mut name).is_err() {
        println!("Error accessing stdin");
    } else {
        let name = name.trim();
        println!("Hello {name}");
    }
}
