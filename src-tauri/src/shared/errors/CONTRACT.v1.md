# Native errors: first contract

Revision: 1 · State: specified · Task: native-errors

## Purpose and dependency boundary

Provide native failure classification and diagnostic cause preservation for future
application/adapters. The first scheduled consumer is preference operation error
mapping. This is a pure standard-library-only leaf; no native framework, sibling
module, serialization, logging or IO imports.

## Vocabulary and semantics

Ten canonical names: unauthenticated, forbidden, rate_limited, unavailable,
timeout, canceled, internal, not_found, invalid, conflict. Names are exact lowercase
ASCII; parsing neither trims nor folds case. Native classification is not an
assertion that every operation can produce every kind. Domain-owned error types
may remain more specific and be mapped explicitly by application/transport.

A failure owns its kind and diagnostic message. Attaching a cause preserves those
outer values; it does not infer or replace classification from the cause's text
or kind. Different occurrences with equal contents are not the same occurrence.
Diagnostics are not approved public UI messages. No serialization/public projection,
fields/retry metadata, generic retry predicate, aggregate errors, cause traversal
or transport policy is part of this slice. Those require their own contract.

### Rust API and language-specific cases

Module `shared::errors`; public items within the private shared module:

```rust
pub enum Kind {
    Unauthenticated, Forbidden, RateLimited, Unavailable, Timeout,
    Canceled, Internal, NotFound, Invalid, Conflict,
}
impl Kind {
    pub fn as_str(self) -> &'static str;
    pub fn parse(text: &str) -> Option<Self>;
    pub fn all() -> &'static [Self];
}
pub struct Failure { /* private fields */ }
impl Failure {
    pub fn new(kind: Kind, diagnostic: impl Into<String>) -> Self;
    pub fn kind(&self) -> Kind;
    pub fn diagnostic(&self) -> &str;
    pub fn with_source(
        self, source: impl std::error::Error + Send + Sync + 'static
    ) -> Self;
}
```

Kind implements Debug, Clone, Copy, PartialEq and Eq. No default, integer conversion
or serialization contract. Failure implements Debug, Display and std::error::Error;
Display emits the diagnostic exactly, without appending the source. Failure must
be Send + Sync; it does not implement value equality or require Clone.

with_source consumes the value and replaces any existing source. Error::source
returns the supplied source through the standard error trait. No unsafe code,
external crates or implicit cause traversal. Debug is diagnostic, not a public
projection and not guaranteed to hide messages.

E08: verify source is absent before attachment and downcasts to the supplied concrete
error after attachment/replacement. E09: assert Send + Sync at compile time. E10:
verify Display excludes source text while Error::source preserves it.


## Acceptance scenarios

| ID | Given / when | Required observable outcome |
| --- | --- | --- |
| E01 | Enumerate kinds and parse each canonical name | Exactly the ten names, no duplicates, round trip for each; enumeration order not promised |
| E02 | Parse empty, uppercase, whitespace-padded or unknown text | Rejected; never silently classified as internal |
| E03 | Construct every kind with an ordinary or empty diagnostic | Kind and exact diagnostic preserved; display uses the diagnostic verbatim |
| E04 | Attach a distinct classified cause | Outer kind/diagnostic unchanged; native cause inspection reaches the supplied cause |
| E05 | Attach a foreign error whose message says timeout | No automatic classification; outer classification preserved |
| E06 | Construct two equal-looking occurrences | No content-based native error identity/equality policy is introduced |
| E07 | Read the API | No mutation path to stored fields; no serialization or retry/public-message API |

E07 includes source/API review, not just runtime assertions. Add language-specific
checks below. An empty diagnostic is allowed and must not panic or acquire copy.

## Exclusions and completion

No hidden timestamps/IDs, logging, IO, dependencies or host wiring. Workers may not
edit this contract. Map E01–E07 and language-specific cases to tests/review in the
handoff. Error message redaction happens at a future explicit bridge projection;
never expose this diagnostic Error/Display directly to the frontend.
