# What's Filling the Window? Prompts

Your first prompt contains a lot more than your message, even if you just typed "hello". Most LLM providers have a "hidden" system prompt,
giving the agent basic instructions. This often includes safeguards (protections against performing illegal or "immoral" acts -- immoral
being determined by the prompt author), and basic instructions to the model. Then there's an actual system prompt. It could be as simple
as "You are an AI assistant" or a treatise on ethics - but it defines the model's persona, grounds them in what they are supposed to
do, and... eats your context window.

There's not a lot you can do about system prompt token usage, other than testing different agentic coding harnesses until you find
one that suits you and your budget.
