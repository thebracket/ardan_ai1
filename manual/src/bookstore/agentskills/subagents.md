# Sub-Agents

Sub-Agents are an interesting attempt to fight context-bloat. They definitely have their benefits, but it is very easy to get
completely carried away making sub-agent personalities who conduct extensive philosophical discussions about the nature
of your plan - while you're just trying to get home for the day!

Conceptually, a sub-agent:
* Forks (takes its own copy) of your current context; this step is optional.
* Spawns a NEW session with the LLM, taking a prompt given to it by the parent agent.
* Loops until it is done.
* Returns JUST the result to the parent LLM.

This has the HUGE advantage of not filling up your context window. It can also burn a lot of tokens. You can also
set sub-agents to run with a different model, should you desire. For example, you could create sub-agents for
"easy" tasks that use cheaper/faster models - and save heavy reasoning for the difficult tasks.

Codex (and Claude Code) both ship with some sub-agents, and will use them to explore your codebase, review
changes and similar. They both support creating new agents, which can be used to support a workflow that is
aiming to push for high-quality service creation.

