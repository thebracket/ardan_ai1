---
name: rust-service-endpoint-testing
description: Test changed Rust service web endpoints in Docker against a fresh test database and the service OpenAPI definition. Use when a task changes or adds web-service APIs, handlers, routes, request/response schemas, or versioned endpoints, and run it at task completion.
---

# Rust Service Endpoint Testing

Use this skill when a task changed or added web services. Run this workflow at task completion, and correct any failures immediately before closing the task.

## Workflow

1. Build and launch the service in Docker, pointing at a fresh TEST database.
2. Parse the OpenAPI endpoints for the service.
3. Use Curl (or a Python script) to test each endpoint.
4. Cleanup the test database.

## Requirements

- This workflow should run at the completion of any task that changed or added web services.
- Any failures should be immediately corrected.
- Use the service OpenAPI definition as the source of truth for which endpoints must be exercised.
- If multiple API versions exist, ensure the tests cover the correct versioned OpenAPI docs endpoint such as `/v1/api_docs/`.
