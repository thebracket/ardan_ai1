# Roast my Plan

Now for the fun part. We're going to make a new skill, intended to be invoked on demand rather than automatically. The skill
invites Codex to roast our plan - in nicer language.

This is based on the [grill-me skill](https://github.com/mattpocock/skills/blob/main/grill-me/SKILL.md?plain=1) that has been
floating around Reddit for a while.

The skill is relatively simple:

```markdown
---
name: grill-me
description: Interview the user relentlessly about a plan until reaching shared understanding, resolving each branch of the decision tree. Use when user wants to stress-test a plan, get grilled on their design, or mentions "grill me".
---

I am working on a specification, stored in PLAN.md . Please read the plan file, and then
interview me relentlessly about every aspect of this plan until we reach a shared understanding.
Walk down each branch of the design tree, resolving dependencies between decisions one-by-one.
For each question, provide your recommended answer.

Ask the questions one at a time.

If a question can be answered by exploring the codebase, explore the codebase instead.

As decisions are made, APPEND the detail to a `# DECISIONS` section at the end of the PLAN.md file

Important: use the `request_user_input` tool for questions.
```

So let's give it a go. With the filled out PLAN.md file, let's try it!
