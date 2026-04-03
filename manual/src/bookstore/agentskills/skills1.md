# Skills

Skills sound amazing, but they are actually really simple. They are an [open standard](https://agentskills.io/home) - and are really
just a way to selectively inject information into your prompt. Despite being an open standard, they work slightly differently on
different agent platforms. Because of this, I recommend using your agent to create a stub skill that you can then fill out.

> You *can* have the agent write the skill for you. Sometimes, that's a good idea - but be aware that your instructions will pass through the LLM and may or may not resemble what you intended.

Let's try it:

```
codex
› $skill-creator Create a stub skill for me to edit (in this repo, not global). The skill is named "Rust Service Architecture" and is invoked when      
  creating or updating a service.
```

After a while (it would be a lot quicker to just make the directories and file by hand the first time), Codex has created:

```
skills
└── rust-service-architecture
    ├── agents
    │   └── openai.yaml
    └── SKILL.md
```

It created a parent directory named `skills`, and a sub-directory named `rust-service-architecture`. That contains `SKILL.md` and `agents/openai.yaml`. Let's start with the YAML file:

```yaml
interface:
  display_name: "Rust Service Architecture"
  short_description: "Create or update Rust service structure"
  default_prompt: "Use $rust-service-architecture to create or update a Rust service in this repository."
```

The YAML file contains the skill description read by the Codex coding harness. It becomes available as a `$` command - you can type `$rust-service-architecture` to inject the contents of `SKILL.md` into your context - just like a slash command. It *also* makes the LLM aware
of the existence of the skill, and the LLM can invoke it - gaining the knowledge. So it's still context injection like AGENTS.md, but
only injected on demand.

The placeholder `SKILL.md` file is rather pointless:

```markdown
---
name: rust-service-architecture
description: Create or update a Rust service in this repository. Use when adding a new service, restructuring service boundaries, wiring routes/state/storage, reorganizing modules or crates, or refactoring an existing service while keeping workspace conventions, `LAYOUT.md`, tests, and Docker verification aligned.
---

# Rust Service Architecture

## Overview

Use this skill to shape service structure before or during significant backend changes. Start from the current workspace and existing service patterns, then make the smallest architectural change that satisfies the request.

## Core Workflow

1. Inspect the current workspace, affected crates, and existing service/module conventions.
2. Classify the request as one of:
   - creating a new service
   - extending an existing service
   - refactoring responsibilities across modules or crates
3. Define the service boundary.
(and on, and on, and on)
```

The part in `---` is the *metadata* that the LLM sees. The skill name, and a description telling the LLM when the skill is applicable. The rest is just another prompt.

> Be *really careful* of downloading skills. Skills are injected into your LLM prompt on-demand, and there's no guaranty that they don't send your API keys elsewhere, format your hard drive, or replace every instance of Herbert with Cheese. There have already been documented cases of people using non-printing unicode to hide malicious intent inside skills.
