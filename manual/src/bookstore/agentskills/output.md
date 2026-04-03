# Output Validation

We *should* have decent unit testing in place for the next generation, and we've provided some user interface
guidelines - but we're lacking any end-to-end testing.

We can make use of the OpenAPI documentation to test endpoints, and use an MCP server named `Playwright` to
test that the user interface is functional.

## Docker Testing

```
Create a new skill for Docker testing. After any changes to the Dockerfile,
Docker Compose setup, validate that:

a) Docker is performing a multi-stage build to minimize the output image size.
b) If `reqwest` or other services that require TLS are part of the setup, `ca-certificates` and `libssl` must be included in the image.

This workflow must run at the completion of any task that changes the Dockerfile or
Docker Compose setup.
```

## API Endpoint Testing

Prompt:

```
Create a new skill for endpoint testing. This provides a workflow:

1. Build and launch the service in Docker, pointing at a fresh TEST database.
2. Parse the OpenAPI endpoints for the service.
3. Use Curl (or a Python script) to test each endpoint.
4. Cleanup the test database.

Any failures should be immediately corrected.

This workflow should run at the completion of any task that changed or added web services.
```

## User Interface Testing

This will require that you install Playwright MCP. The easiest way is, oddly enough, to ask Codex
to help!

```
Create a new skill for user-interface testing. This provides a workflow:

1. Build and launch the service in Docker, pointing at a fresh TEST database.
2. Use Playwright to test all changed user interfaces.
3. All changed functionality must be tested.
4. Cleanup the test database.

Any failures should be corrected immediately.

This workflow should run at the completion of any task that changed or added user interface elements.
```
