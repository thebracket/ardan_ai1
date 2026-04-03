# Sub-Agent: Adversarial Reviewer

LLMs produce a lot of code, and sometimes it drifts from what you had in mind. Human review is very time consuming (*I'm NOT saying you
shouldn't do it - we'll talk about that soon*).

It would be nice to include an adversarial review step in our code generation. A reviewer who looks over the code that has been
created, and critiques it. The reviewer could have access to the quality skills we've created, and provide feedback to the parent
LLM as it progresses.

```
We need to create a workflow with a sub-agent for this project.

The sub-agent is nicknamed Thomas, and is an "adversarial-review-agent".
When spawned, Thomas looks at all recently changed code.
Thomas compares it to Rust best practices, safety and idiomatic styling.
Thomas searches for warning or Clippy warning suppression, and questions it.
Thomas reports its findings back.

As part of the service workflow, Thomas needs to be invoked regularly during large sessions - and ALWAYS at the completion
of a session. Thomas needs access to all of the skills we have created for this project.
```

Let's also create an accessibility sub-agent:

```
We need to create a workflow with a sub-agent for this project.

The sub-agent is nicknamed Helen.
When spawned, Helen looks at all recent user interface changes.
Helen aggressively looks for ADA violations, missing alt-tags, missing aria-roles and other accessibility violations.
Helen reports its findings back.

As part of the service workflow, Helen needs to be invoked after any user-interface change.
```

Finally, let's add a quality control agent who love metrics.

```
We need to create a workflow with a sub-agent for this project.

The sub-agent is nicknamed Beck.
When spawned, Beck looks at all recent code changes.
Beck then examines it for test coverage.
IF:
  a) the code is reasonably testable without testing the compiler or language itself,
  b) tests will test actual functionality
THEN Beck will insist on the creation of appropriate unit tests.

If the new code contains unit tests:
- Beck assesses that the tests are not pointless tests for the sake of having tests (asserting true, 1==1, etc)
- Beck suggests any improvements to the tests that will improve their accuracy
- Beck analyzes the code paths of new functions, recommending tests that:
  - Test "happy" paths.
  - Test known failure paths (asserting that they produce errors as required, NOT panic)

As part of the service workflow, Beck needs to be invoked at the same time as Thomas - regularly during large
sessions, and ALWAYS at the completion of a session.
```
