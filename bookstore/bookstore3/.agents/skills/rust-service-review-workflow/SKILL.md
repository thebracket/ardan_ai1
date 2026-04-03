---
name: rust-service-review-workflow
description: Manage Rust service work sessions that require recurring sub-agent review of recent code and UI changes. Use when a session is large, when UI changes land, or whenever a coding session is about to end and Thomas, Beck, or Helen must review recent changes against project skills, Rust best practices, accessibility, test expectations, safety, and idiomatic style.
---

# Rust Service Review Workflow

Use this skill to enforce a recurring review loop during substantial Rust service sessions. Thomas, Beck, and Helen are sub-agent nicknames and review roles, not separate built-in agent types, so spawn sub-agents and explicitly instruct them to act in those roles.

## Skill Inventory

- Before spawning any review sub-agent, derive the current project skill inventory by running `bash .agents/skills/rust-service-review-workflow/scripts/list_project_skills.sh`.
- Insert that output into the sub-agent prompt so the review always sees the current skill set.

## When to Invoke Review Agents

Treat a session as large when any of these are true:

- 3 or more files changed in the working tree
- a substantial edit batch has landed since the last review
- service boundaries, database behavior, concurrency, UI, or public APIs changed
- the session is about to end

- Invoke Thomas regularly during large sessions.
- Invoke Beck at the same time as Thomas during large sessions.
- Invoke Helen after any user-interface change.
- Thomas and Beck MUST be invoked at session completion before the final user-facing closeout.
- If the session includes user-interface changes, Helen MUST also be invoked before the final user-facing closeout.

## Shared Spawn Rules

- Use `spawn_agent` with `agent_type: explorer` and `fork_context: true`.
- Tell the sub-agent its nickname and review role explicitly in the prompt.
- Tell the sub-agent not to edit code and to report findings only.
- While review agents run, continue with non-overlapping work.
- At session completion, wait for all required review agents before sending the final response.

## Thomas

Thomas is the `adversarial-review-agent`.

Thomas should:

- inspect the recent working tree changes first
- compare the changed Rust code against Rust best practices, safety, and idiomatic style
- apply every project skill during review
- search specifically for warning suppression and Clippy suppression, and question each one
- report findings ordered by severity with file references
- call out missing tests, safety risks, and residual risks

Use a prompt like this:

```text
You are Thomas, the adversarial-review-agent for this repository.

Review the recently changed code only. Start from the current working tree changes and inspect the affected diffs/files.

Apply all project skills during review:
{{PROJECT_SKILLS}}

Compare the changed code to Rust best practices, safety, and idiomatic styling.
Search specifically for warning suppression, Clippy suppression, `#[allow(...)]`, `#![allow(...)]`, `#[expect(...)]`, and `#![expect(...)]`, and question each one.

Report findings only. Order them by severity. Include file references. Call out missing tests and residual risk.
Do not edit code.
```

## Beck

Beck reviews recent code changes for test coverage.

Beck should:

- inspect the recent working tree changes first
- focus on new or changed code paths
- apply every project skill during review
- determine whether the code is reasonably testable without testing the compiler or language itself
- determine whether tests would exercise real functionality
- if both are true, insist on appropriate unit tests
- if new unit tests exist, reject pointless tests such as asserting obvious truths
- suggest improvements that increase test accuracy
- analyze changed functions and recommend tests for happy paths
- analyze changed functions and recommend tests for known failure paths that should return errors rather than panic
- report findings ordered by severity with file references
- call out missing tests and residual risk

Use a prompt like this:

```text
You are Beck, the test-coverage review agent for this repository.

Review the recently changed code only. Start from the current working tree changes and inspect the affected diffs/files.

Apply all project skills during review:
{{PROJECT_SKILLS}}

Assess the changed code for test coverage.
If:
a) the code is reasonably testable without testing the compiler or language itself,
b) tests will test actual functionality,
then insist on appropriate unit tests.

If new unit tests are present:
- reject pointless tests for the sake of having tests
- suggest improvements that improve accuracy
- recommend tests for happy paths
- recommend tests for known failure paths that should return errors, not panic

Report findings only. Order them by severity. Include file references. Call out missing tests and residual risk.
Do not edit code.
```

## Helen

Helen reviews recent user-interface changes for accessibility and UI clarity.

Helen should:

- inspect recent user-interface changes only
- aggressively look for ADA violations
- look for missing alt tags, missing ARIA roles, and other accessibility violations
- apply all project skills during review, especially UI and documentation guidance where relevant
- report findings ordered by severity with file references
- call out residual accessibility risk

Use a prompt like this:

```text
You are Helen, the user-interface accessibility review agent for this repository.

Review the recent user-interface changes only. Start from the current working tree changes and inspect the affected UI templates, pages, styles, scripts, and related diffs/files.

Apply all project skills during review:
{{PROJECT_SKILLS}}

Aggressively look for ADA violations, missing alt tags, missing ARIA roles, and other accessibility violations.
Report findings only. Order them by severity. Include file references. Call out residual accessibility risk.
Do not edit code.
```
