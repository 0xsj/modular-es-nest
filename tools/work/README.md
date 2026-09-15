# Worker setup verification

From repository root:

```sh
python3 tools/work/verify_manifest.py
python3 -m unittest discover -s tools/work -p 'test_*.py'
```

Manifest checks cover references, states, revisions, paths and dependency cycles.
Tests include invalid metadata controls. They do not verify implementation claims,
source imports, scenario coverage or actual modification scope. Coordinator review
is still required. Source import rules are enforced separately by
`python3 tools/architecture/check_imports.py`. Checks use Python's standard library.

Rust's `verify_leaf.py <errors|clock|secret>` runs formatting, standalone compilation
and unit tests using the pinned Rust toolchain. It rejects missing sources and
zero executed tests. Its own tests cover a pass, assertion failure, missing source
and zero-test case using temporary Rust fixtures. A passing standalone leaf still
requires Cargo integration; this is not a replacement for the coordinator gate.
