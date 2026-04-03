# Bookstore: Third Try

We now have a pretty cool agent setup:

* We have an AGENTS.md file describing our project.
* We have a thorough multi-step plan.
* We have skills defining the code quality and taste we want.
* We have sub-agents ready to work.

So, let's give it a go! I'm using the following prompt to Codex:

```
PLAN2.md contains a plan for what we're creating, and detailed implementation steps.
Steps MUST be performed in order, and must not be skipped.

You need to loop:

1. Re-Read PLAN2.md from disk (to ensure that it is fresh, and in-context)
2. Select the next unchecked (`[ ]`) task.
  1. Task loop:
    1. Attempt to implement the task.
    2. Spawn a sub-agent tasked with verifying the VERIFICATION step from the task.
    3. Repeat until verified.
    4. Perform the workflow verification steps that apply to the type of work
      performed and apply improvements.
    5. Repeat until the task is both verified and passes workflow review
  2. Mark the task as done (checkbox becomes `[x]`)
3. Repeat until all tasks are complete.
```
