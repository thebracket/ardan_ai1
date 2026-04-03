# Garbage In, Garbage Out

The LLM didn't provide any error-handling, and instead used `expect`. The program will crash if `stdin` is unavailable. Maybe that's
ok in this case - but if you normalize it being ok, you may wind up all over the Internet [repeating the Cloudflare incident](https://blog.cloudflare.com/18-november-2025-outage/).

LLMs are a lot like programming languages: *garbage in, garbage out* still applies. In some ways, they are more dangerous than a programming
language. If you fail to specify details, the LLM will generally *invent* what it thinks you mean.

## Planning Mode

Popular agentic coding harnesses mitigate this somewhat with planning mode. So let's try it here. I've created a `hello_ai3` project,
launched Codex, and given the same prompt to `planning mode` (shift-tab):

![](./hello_plan.png)

Sadly, Codex didn't ask me any questions - and the plan still doesn't contain any error handling.

So I explicitly continued planning and added:

```
Do not use unwrap or expect, handle errors gracefully.
```

This produced an updated plan:

![](./hello_plan2.png)

With this plan, Codex was able to include error handling:

```rust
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
```

> *Takeaway 2*: LLMs give you what you ask for, not what you thought you asked for.
