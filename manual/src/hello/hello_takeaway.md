# Takeaways from Saying Hello: Non-Determinism

In this case, the LLM produced a working program. With the exception of error-handling, the two produced similar code to
what I --- an experienced Rust developer --- would come up with. In some cases, that's sufficient.

But let's underline:

Large Language Models (*LLMs*) are not a magical box that thinks about your problem, works hard on your behalf, and comes up with
a great solution. LLMs are **Non-Deterministic**. This should worry you, if you do anything critical. The Transformer architecture inherently tries to select the "most important" neural-network activations for a given prompt, and will randomly choose between likely candidates when generating results. The drift on a 15 line program is minimal - but present. Even 15 lines of code that appear in books, GitHub examples, tutorials --- very well covered by the LLM's training data --- isn't the same twice.

This *should* scare you. Let's take a moment to walk through how an LLM responds to your prompt:

1. Your prompt is *tokenized*. Characters (or groups of characters) are turned into numbers. (Aside: this is why "how many R's are there in strawberry?" baffled LLMs for so long; the LLM would see `rr` as a single token).
2. The prompt is *vectorized* into a big vector - list of tokens.
3. The vector is fed as input into a large neural network.
  - Concepts that "match" the prompt "light up" - become active.
  - Transformer layers identify which parts of the network are giving "useful" signal and highlight those for the next layer.
4. Reasoning *may* be applied. "Chains of thought" patterns are appended to the input, and the result run through the network again. This can lead to more areas of the network "lighting up", and applicable weights changing.
5. Result generation produces the "most likely" set of tokens for the input. This process includes randomization: a set of likely options is presented, and the output is randomly selected from the most likely candidates. (You can tweak this with temperature, top_k and random seed settings).

In other words, unless your temperature and top_k settings are set to be perfectly deterministic AND you always use the same random seed - on the same model - you *will* get a different answer every time.

> *Takeaway 1*: LLMs are inherently non-deterministic. You won't get the same answer twice. Both may work.
