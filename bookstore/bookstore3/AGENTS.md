# Bookstore Service

This service provides an example back-end for a bookstore. It is written in Rust, uses Axum and SQLite.
It is a Rust workspace.

## Layout

Maintain an accurate list of crates in LAYOUT.md. Always update the layout if crates change.

## Dev Environment
- You may test with regular Rust tooling.
- You should test completed features in Docker.

## Testing
- Workspace tests are available with `cargo test --workspace`.
- End-to-end tests should be performed by interacting with Docker.
- Use the `rust-service-endpoint-testing` skill at the completion of any task that changed or added web services.
- Endpoint testing workflow: build and launch the service in Docker against a fresh TEST database, parse the OpenAPI endpoints, test each endpoint with Curl or Python, then clean up the test database.
- Use the `rust-service-ui-testing` skill at the completion of any task that changed or added user interface elements.
- User-interface testing workflow: build and launch the service in Docker against a fresh TEST database, test all changed UI with Playwright, ensure all changed functionality is exercised, then clean up the test database.
- Any Docker endpoint or UI testing failures should be corrected immediately.

## Adversarial Review Workflow
- Use the `rust-service-review-workflow` skill when a coding session becomes large or is wrapping up.
- Before spawning review sub-agents, derive the current project skill inventory with `bash .agents/skills/rust-service-review-workflow/scripts/list_project_skills.sh`.
- Spawn a sub-agent nicknamed `Thomas` to act as the `adversarial-review-agent`.
- Spawn a sub-agent nicknamed `Beck` to review test coverage.
- Spawn a sub-agent nicknamed `Helen` to review user-interface accessibility after UI changes.
- Thomas must review all recently changed code against Rust best practices, safety, idiomatic styling, and all project skills in `.agents/skills/`.
- Beck must review recent code changes for test coverage and insist on meaningful unit tests when the code is reasonably testable and tests would exercise actual functionality.
- Helen must review recent user-interface changes aggressively for ADA issues, missing alt tags, missing ARIA roles, and other accessibility violations.
- Thomas must search for warning suppression and Clippy suppression and question each occurrence.
- Invoke Thomas regularly during large sessions.
- Invoke Beck at the same time as Thomas during large sessions.
- Invoke Helen after any user-interface change.
- Treat a session as large when multiple files changed, a substantial edit batch landed, or service boundaries/public APIs/DB/concurrency/UI behavior changed.
- ALWAYS invoke Thomas and Beck before the final user-facing completion message for a coding session.
- If the session includes user-interface changes, invoke Helen before the final user-facing completion message as well.
- While review agents run, continue non-overlapping work locally. Before the final response, wait for the required review agents and integrate or report the findings.
