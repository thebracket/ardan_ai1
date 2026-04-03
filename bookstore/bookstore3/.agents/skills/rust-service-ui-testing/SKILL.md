---
name: rust-service-ui-testing
description: Test changed Rust service user interfaces in Docker with Playwright against a fresh test database. Use when a task changes or adds user-interface elements, pages, forms, navigation, dashboards, or frontend interactions, and run it at task completion.
---

# Rust Service UI Testing

Use this skill when a task changed or added user interface elements. Run this workflow at task completion, and correct any failures immediately before closing the task.

## Workflow

1. Build and launch the service in Docker, pointing at a fresh TEST database.
2. Use Playwright to test all changed user interfaces.
3. All changed functionality must be tested.
4. Cleanup the test database.

## Requirements

- This workflow should run at the completion of any task that changed or added user interface elements.
- Any failures should be corrected immediately.
- Focus the Playwright coverage on changed pages, changed flows, changed forms, changed navigation, and changed interactive behavior.
