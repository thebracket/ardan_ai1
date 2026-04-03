# First Try - Tests

The bookstore came with 5 unit tests already. Not bad, but not amazing code coverage. It also makes one very common, but nasty, mistake:
the tests rely on the API key added by the migration. SQLX has a [testing system](https://docs.rs/sqlx/latest/sqlx/attr.test.html) for this!

## Lessons Learned

- Tests
  - Use SQLX test fixtures when tests require database content. Do NOT include test keys in migrations!
  - Database functions should include unit tests in the module they are testing.
  - Tests can test the API functions. You can use [axum_test](https://docs.rs/axum-test/latest/axum_test/) if it helps.
  - It's ok for tests to overlap.
  - Tests must be idempotent, and not fail if run out of order or concurrently.
  - Creating mocks for tests is acceptable ONLY if there isn't a safe way to test using fixtures.
  - Include integration tests in the `tests` directory; unit tests live in the same file as the unit being tested.
