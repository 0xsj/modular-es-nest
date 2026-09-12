# Native errors: classification, ownership and public projection

Revision: 2 · State: specified · Task: native-errors

Supersedes [revision 1](CONTRACT.v1.md). The user selected n2f's responsibility
split and condition-preservation semantics, mirrored idiomatically in Go/Rust.
Coordinator revision before implementation; no native bridge encoding is selected.

## Changes from revision 1

`New` / `Failure::new` now receives an explicitly public-safe message for
non-Internal kinds. Internal text remains diagnostic-only. Private context belongs
in details and causes. The existing Diagnostic/diagnostic accessor and Error/Display
retain the exact constructor message, including empty text, and do not append a
source. They are diagnostic APIs, never the frontend projection. Existing v1
call sites must be audited for sensitive text before public projection is used;
currently only leaf tests call these constructors.

Go derivation now preserves condition identity (not content equality):
`errors.Is(template.WithCause(cause), template)` is true. Rust preserves local
cases through typed Context<E>, without introducing pointer identity or requiring
Failure/source equality or cloning. Revision 1's prohibition on metadata and public
projection is replaced by the APIs below. Retry and transport policy remain excluded.

## Shared promises

Ten exact lowercase kinds remain unchanged. Parsing never trims or folds case.
A condition identifier is an optional module-owned string, e.g.
`workspace.name_taken`. It is not a new kind or a Rust concrete type name. Empty
identifier means absent. Public field problems and private details are independent
string maps; merges retain unrelated keys and incoming values replace collisions.
No global error registry or cross-domain imports.

The OUTERMOST explicit classification owns kind, message, type and fields together.
Do not inherit missing outer metadata from a cause. Context annotation preserves
classification; explicit translation replaces it and retains diagnostic source.
Unclassified failures stay unclassified until a boundary explicitly translates
them. Internal and unknown public projections are exactly `internal error`, with
Internal kind, no identifier and no fields. Empty messages on other classified
kinds project `request failed`. Private details and sources never appear in public
snapshots. Public-safe content is a caller contract, not an automatic sanitizer.

Public snapshots are independent owned values. Builders cannot mutate their
inputs or earlier Go errors; Rust consuming builders transfer ownership. Foreign
cause objects are opaque, not deeply immutable. Replacing a source preserves all
outer classification and metadata, not the previous source. Public projection is
transport-neutral: no JSON envelope, HTTP status, retry-after or bridge registration.

## Rust public API

Keep Kind::{all,parse,as_str}, Failure::{new,kind,diagnostic,with_source} and native
Error/Display/Debug from revision 1. Split responsibilities into kind, failure,
classification, context and public modules, reexported by errors/mod.rs.

```rust
pub struct Classification<'a> {
    pub kind: Kind,
    pub error_type: Option<&'a str>,
    pub message: &'a str,
    pub fields: Option<&'a std::collections::BTreeMap<String, String>>,
}
pub trait Classified: std::error::Error {
    fn classification(&self) -> Option<Classification<'_>> { None }
}
// Failure implements Classified.
impl Failure {
    pub fn with_type(self, value: impl Into<String>) -> Self;
    pub fn with_field(self, key: impl Into<String>, value: impl Into<String>) -> Self;
    pub fn with_fields(self, values: std::collections::BTreeMap<String, String>) -> Self;
    pub fn with_detail(self, key: impl Into<String>, value: impl Into<String>) -> Self;
    pub fn with_details(self, values: std::collections::BTreeMap<String, String>) -> Self;
    pub fn with_boxed_source(self, source: Box<dyn std::error::Error + Send + Sync + 'static>) -> Self;
    pub fn details(&self) -> &std::collections::BTreeMap<String, String>;
}
pub struct Context<E> { /* private fields */ }
impl<E> Context<E> {
    pub fn new(operation: impl Into<String>, inner: E) -> Self;
    pub fn inner(&self) -> &E;
    pub fn into_inner(self) -> E;
}
pub struct PublicInfo {
    pub kind: Kind,
    pub message: String,
    pub error_type: Option<String>,
    pub fields: std::collections::BTreeMap<String, String>,
}
pub fn public_info(classification: Option<Classification<'_>>) -> PublicInfo;
```

Classification derives Debug, Clone, Copy; PublicInfo derives Debug, Clone,
PartialEq, Eq. Context derives Debug, implements Display with exact operation
text, Error for E: Error + 'static, and Classified for E: Classified + 'static.
Context::source returns the typed inner error; classification delegates without
inspecting arbitrary sources. No Clone/Eq requirement on E. Classified itself does
not require Send + Sync; Failure's boxed source retains those bounds.

public_info is called only for an actual Err. None denotes an unclassified error,
not successful Result or optional absence. Unknown custom errors/aggregates can
implement Classified with its default None. A foreign runtime cancellation must
be explicitly mapped by its adapter. No generic source walker or domain registry.
with_boxed_source preserves direct downcast to the original object, not a box wrapper.


## Acceptance scenarios

Retain v1 E01–E10 coverage except the explicitly revised API/identity exclusions.
New cross-language scenarios:

| ID | Observable promise |
| --- | --- |
| P01 | Non-Internal public view contains the selected kind/message/identifier/fields; details/source excluded |
| P02 | Internal and unclassified errors expose only the fallback, even with private message/type/fields |
| P03 | Empty identifier is absent; empty non-Internal message uses request failed |
| P04 | Input maps, derived maps and independent public snapshots cannot mutate stored metadata |
| P05 | Metadata merges retain unrelated keys, incoming collision wins; public fields and private details stay separate |
| P06 | Context preserves classification, condition/local variant and its source |
| P07 | Explicit outer translation retains the source but never inherits its public metadata or private details |
| P08 | Replacing a source preserves all outer metadata and replaces only the source |
| P09 | Actual unknown error differs from success/absence; aggregate without explicit summary is unclassified regardless of item order |
| P10 | Cancellation/timeout survive context; text alone never classifies a foreign error |

R01: Context preserves a domain enum case and its data through inner/into_inner.
R02: source remains downcastable, including with_boxed_source. R03: classification
through Context retains empty-type normalization; no automatic aggregate selection.


No new external dependencies, logging, time, ID generation, implicit retry or
native SDK imports. Domains may use the shared vocabulary, but own their cases.
Return errors through intermediate layers; observation belongs to the handling
boundary. Tests are implementation-visible. Worker handoff maps old and new
scenarios, records exact commands, API review and limitations.
