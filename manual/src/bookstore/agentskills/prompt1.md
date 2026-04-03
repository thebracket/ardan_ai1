# Improving Your Prompt

When we built the bookstore, we used two-phases of prompting:

1. Enter `plan` mode. Provide our original specifications.
  - Codex performs question-and-answer to clarify the prompt.
2. Codex writes a NEW prompt (the plan) and implements the new plan.

This workflow can be *very* helpful for finding holes in your specification, but it carries some inherent risks:

1. The final plan may be very large, and you didn't *really* read it. Verification fatigue is a thing, and studies show that repeated verification tends towards "saying yes" rather than reading. So it's ok - everyone does it.
2. The final plan might not ACTUALLY contain all of your specifications. Especially for large prompts, some details may have been dropped.
3. In the process of rewriting your specification into the plan, there's a chance that some details were hallucinated. Remember that LLMs with the current design literally cannot avoid hallucination - even a perfect specification *might* mutate.

Despite this, the question-and-answer portion of the process is *very* useful. Let's not throw the baby out with the bathwater - and develop
a process that is significantly more likely to preserve the details of our plan, AND find the missing details.
