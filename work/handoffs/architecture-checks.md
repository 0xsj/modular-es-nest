# architecture-checks handoff

Contract revision: 1 (`tools/architecture/RULES.md`). Implemented and
coordinator-integrated on 2026-09-12.

Files: `tools/architecture/check_imports.py`, `test_check_imports.py`,
`RULES.md`, `README.md`. Standard library only. The same script and tests
are carried in the Wails repository; each repository stays independent.

Scenario coverage: C01 is the run against the real tree; C02 and C03 are the
Go fixture tests; C04 is `RustRules.test_c04_super_inline_tests_and_persistence`
with the nested-use and inline-block unit checks; C05 is implied by both
fixture classes sharing one rule table.

Verification: `python3 tools/architecture/check_imports.py`: passed, 75
files, 340 internal imports, 0 violations. `python3 -m unittest discover -s
tools/architecture -p 'test_*.py'`: 10 tests passed. A probe file placed in
the preferences domain importing the memory adapter was refused with one
violation naming the file, the import and the rule, then removed.

Limitations: source-text analysis; no compilation, re-export following or
frontend coverage. Inline `#[cfg(test)]` blocks are skipped by brace
matching; a test module declared as a separate file must be named
`tests.rs` or end in `_test.rs` or `_tests.rs` to receive the test
exemption. Not wired into CI.
