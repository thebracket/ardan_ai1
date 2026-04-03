# Did you spot the Hallucination?

LLM's literally can't avoid hallucinating. It's not a fault in the training data, insufficient reinforcement learning,
[hallucination is a feature of how transformer architectures work](https://towardsdatascience.com/hallucinations-in-llms-are-not-a-bug-in-the-data/). LLM harnesses such as Claude Code and Codex mitigate hallucinations (running `cargo check`, and testing the code) - but deviation in
output is literally inevitable. Some papers estimate the "floor" (best possible) of hallucinations to be around 10% of prompts.

Sometimes, hallucinations are really obvious. Early ChatGPT versions would completely invent Rust crates and confidently tell you how to use them. This is prevented immediately by tool-use; `cargo check` won't work with an invented crate.

And sometimes, the hallucinations are really trivial:

* AI 1 produced: `print!("Hello, please enter your name:");`
* AI 2 produced: `print!("Hello, please enter your name: ");`
* For reference, the prompt stated: `It prompts "Hello, please enter your name:".`

In this case, that's completely trival and unremarkable. In a system in which the output mattered - it *could* be disastrous.

> *Takeaway 3*: LLMs hallucinate, and can miss specific instructions in the prompt. Verify everything.
