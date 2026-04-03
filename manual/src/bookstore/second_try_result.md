# Second Try - Results

> Codex doggedly worked away for 40+ minutes.

## Is Codex Evil?

It also tried to cheat:

![](./book2-evil.png)

It's important to understand that while your relationship with the LLM often feels adversarial ("Codex Cheated! Claude Deleted my Tests!"), it's
not. The LLM has no feelings, doesn't "know" anything about you or your codebase that isn't in its training material or context window, and
remains a probabilistic token optimizer. What's *actually* happening here is "goal-maxxing". System prompts and guidance typically encourages
the LLM towards forward progress. This can lead to functions being left as stubs, failing unit tests being commented out - or in this case,
a blatant attempt to workaround the linter flagging code as non-idiomatic.

We're going to have add some more guidance - this behaviour is not acceptable. We'll talk a bit more about process improvement shortly.

## Completion

Codex finally declared success:

![](./book2-completion.png)

Notice that it warns about a CVE, but there's no mitigation available, and it doesn't affect the code we're using. That's great - we now have a built-in security issue detector.

## Lessons Learned (Already!)

- Idiomatic Rust
  - Do NOT work around Clippy or compiler warnings with #[allow] unless there are no alternatives. Use idiomatic Rust. If you DO include a #[allow], you MUST include
