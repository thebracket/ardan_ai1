# Hello, What's Your Name

I've written a very simple Rust program; it's a pretty standard example from books teaching you to write Rust.

I started with:

```bash
cargo new hello_human
```

```rust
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
```

I spend about two minutes putting this together. It bails out if `stdin` isn't available, otherwise it
prints back a trimmed (removing the `\n` from the end) version of the name.

Then I created two more projects:

```bash
cargo new hello_ai1
cargo new hello_ai2
```

In each of them, I ran `codex` (5.4-xhigh) with the following prompt:

```
Create a simple Rust program.
- It prompts "Hello, please enter your name:".
- It reads the user's name from stdin.
- It prints "Hello {name}"
```

![](./two_hellos.png)

There should be lots of examples of this in the training data! Each took about 1 minute, including running the program and
testing it.

The **good news**:
* Both produced a working program.
* Neither added any dependencies (you don't need them).

The **not so good news**: the programs are not the same.

The **bad news**: neither attempts any error handling, uses `expect` on the input. Not a big deal for a little demo, but this could easily ruin your day in a real program.

### LLM 1's Output

```rust
use std::io::{self, Write};

fn main() {
    let mut name = String::new();

    print!("Hello, please enter your name:");
    io::stdout().flush().expect("failed to flush stdout");

    io::stdin()
        .read_line(&mut name)
        .expect("failed to read name");

    println!("Hello {}", name.trim());
}
```

### LLM 2's output

```rust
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
```

### Spot The Difference

```diff
6c6
<     print!("Hello, please enter your name:");
---
>     print!("Hello, please enter your name: ");
13c13,14
<     println!("Hello {}", name.trim());
---
>     let name = name.trim();
>     println!("Hello {name}");
```

So in this case, the differences are minimal. There's an extra space in "Hello, please enter your name:", and one of the two LLMs decided
that `trim()` deserved to be on its own line.
