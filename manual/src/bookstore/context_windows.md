# Context Windows

While Codex was chugging away making the bookstore, I saw the dreaded words "Context Compacted" appear - and the "available context" counter ticking downwards. This is often a sign that an LLM is going to struggle (especially in Claude Code, in my experience).

## What's going on here?

LLMs have *no memory* beyond their training data. None at all. Conversational memory is faked by repeating the entire conversation so far,
in every single prompt!

For example, compare these two sessions:

<table>
<tr>
<td>
<pre>
>>> Hello, my name is Herbert
Nice to meet you, Herbert! How are you today?
Would you like to chat about something in particular or
just have a casual conversation? I'm all ears (or rather, all text)!
>>> /clear
Cleared session context
>>> What is my name?
I'm a large language model, I don't have any information about your personal identity or name.
Our conversation just started, and I don't retain any information from previous conversations. Each
time you interact with me, it's a new start! If you'd like to share your name with me, I'd be 
happy to learn it and use it in our conversation if you prefer.
</pre>

</td></tr><tr>
<td>
<pre>
>>> Hello, my name is Herbert
Nice to meet you, Herbert! How are you doing today? Is there something I can help you with or
would you like to chat for a bit?
>>> What is my name?
I remember! Your name is Herbert. It's nice to make your acquaintance, Herbert!
</pre>
</td>
</tr>
</table>

When you have a "conversation" with an LLM, each "round" sends the system prompt (and other guidance), the entire conversation up to
that point, and then your new text. For example:

**ROUND 1**
```
SYSTEM PROMPT (e.g. You are a helpful chatbot...)
NEW REQUEST:
>>> Hello, my name is Herbert
```

**ROUND 2**
```
SYSTEM PROMPT (e.g. You are a helpful chatbot...)
PRIOR CONVERSATION:
>>> Hello, my name is Herbert
Nice to meet you, Herbert! How are you today?
Would you like to chat about something in particular or
just have a casual conversation? I'm all ears (or rather, all text)!
NEW REQUEST:
>>> What is my name?
```

> It's actually structured data, JSON or XML.

Codex and other coding agents are doing the same thing. So as each "round" goes by, much of the conversation is relayed back to the LLM
each time (not all of it; coding agents typically prune quite a bit to avoid repeating the contents of files over and over again).

The currently stored context - all the previous messages - is known as the *context window*. While this --- alongside memory tools
and tool use --- is the key to maintaining the illusion of a friendly, sycophantic helper, it is also one of the biggest downsides
and largest obstacles to AI progressing further. Let's look at the implications this brings:

## Long Conversations Cost More!

You aren't just paying per request, you're paying again for all of the previous messages in your conversation window! Many LLM hosting systems (llamacpp, VLLM, etc.) compensate with by keeping a cache of your context, ready tokenized - and charge less for cached tokens.

## Model Amnesia

Despite increasing context windows, LLMs become noticably less productive on long contexts. [Needle in a haystack](https://github.com/gkamradt/LLMTest_NeedleInAHaystack) benchmarks show that even top-end Frontier models are much better at remembering things from the beginning of their context window than they are from later on. Anecdotal evidence shows that enabling "1 million token context windows" on both Claude and OpenAI
models *massively* lobotomizes their performance (as well as eating tokens like candy).

If you think about how transformers work, this makes sense. They scan each layer of activations for "strong signals" - and only propagate those
to the next layer. Adding more and more context means that there is more and more noise - making it less likely that details will show up
strongly enough to be propagated.

## AGENTS.md and Similar Injections Are Expensive

AGENTS.md is regularly reinjected into your context. The April 2026 leak of Claude Code's source code shows that `CLAUDE.md` (Claude's
equivalent ot the otherwise standard AGENTS file) is injected *on every turn*.

So our 79 line AGENTS.md file was re-injected on every single round. And then - due to conversation repetition - it probably appeared multple
times (it's hard to say exactly how often without performing a man-in-the-middle attack on the LLM conversation).

So how do we mitigate this?
