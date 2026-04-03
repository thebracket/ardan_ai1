# What's Filling the Window? Tools

A key feature of LLM agents is that they call tools. They could check the weather, your horoscope - or for coding agents,
edit files, search your codebase, call Python, call bash... Many coding agents have a *lot* of tools. Claude Code has
at least 40!

Every single available tool has to be defined in your call to the LLM. The [OpenAI function calling standard](https://developers.openai.com/api/docs/guides/function-calling)
looks a bit like this:

```js
tools = [
    {
        "type": "function",
        "name": "get_horoscope",
        "description": "Get today's horoscope for an astrological sign.",
        "parameters": {
            "type": "object",
            "properties": {
                "sign": {
                    "type": "string",
                    "description": "An astrological sign like Taurus or Aquarius",
                },
            },
            "required": ["sign"],
        },
    },
]
```

So another chunk of your token budget is being eaten immediately, just by telling the LLM what it can do. This is a bit of a double-edged
sword; you *want* your agent to have enough calls to be useful. You *don't* want your agent to a) have too many tools and be unable to
decide what to do, and b) fill too much of the context budget with tool references!
