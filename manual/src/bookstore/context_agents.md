# What's Filling the Window? Agents.md

Your `AGENTS.md` file is regularly injected into your context window. It's also the first thing we've talked about that you can control.

The Rust guidance we created was 80 lines of text, 5.8kb of text. It'll be smaller tokenized, but that's still taking up a chunk of your
context window (which is probably around 200-300k tokens) - especially if it is being repeated.

Surely, there's a better way?
