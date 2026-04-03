# What's Filling the Window? MCP

MCP - Model Control Protocol - is an [open standard](https://modelcontextprotocol.io/docs/getting-started/intro) that enables
LLMs to communicate with external processes. They typically run either in `stdio` mode (running locally, piping input and output) or
as a streaming HTTP(s) service.

You can do some *really cool things* with MCP. For example, later on we're going to wire up Playwright and automate front-end
testing! You can use MCP to communicate directly with browsers, provide model interfaces for querying databases (and deleting them - be
careful).

Like all cool things, MCP is a tradeoff. When an MCP server is enabled in your agent, your context will include information about
how to use the MCP server. Recent developments offer a trimmed summary - and only expose the full details when the LLM asks (this is
also a tradeoff, because it's now less likely that the tool will be used unless requested by name).

MCP servers can be quite heavy. They can define resources (text to retrieve on demand) and JSON/RPC endpoints for the LLM to call. Every
MCP server declares capabilities, descriptions, definitions of every tool, resource, prompt, etc.

And *all of this* is added to your context window before you even enter your first message!
