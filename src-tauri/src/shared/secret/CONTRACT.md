# Redacted secret: first contract

Revision: 1 · State: specified · Task: native-secret

## Purpose and boundary

An explicit string wrapper prevents routine diagnostic formatting from exposing a
secret. Its scheduled consumer is process configuration/adapter credentials. It is
not a domain requirement, encryption, a keychain, access control or secure memory.
Only standard-library dependencies; no IO, runtime, config or logger imports.

### Rust API

```rust
pub struct Secret { /* private String */ }
impl Secret {
    pub fn new(value: impl Into<String>) -> Self;
    pub fn expose(&self) -> &str;
}
// Implements std::fmt::Display and std::fmt::Debug.
```

Display and Debug both output exactly [REDACTED], including alternate formatting
({:#?}). No Deref, AsRef<str>, Borrow<str>, Into<String>, serialization, equality
or Clone implementations in this slice. S02 covers {}, {:?}, {:#?}. Owned contents
and shared reference exposure suffice; no unsafe code or external crates.


## Acceptance scenarios

| ID | Given / when | Required observable outcome |
| --- | --- | --- |
| S01 | Construct empty, Unicode, newline or ordinary string | Explicit reveal returns the exact input; no trimming/validation |
| S02 | Format through supported diagnostic forms | Exactly the redaction marker [REDACTED], independent of contents |
| S03 | Store two different values | Reveals remain independent; diagnostic output does not distinguish contents |
| S04 | Inspect production surface | No implicit string conversion exposing contents, serialization, setters or equality API |

No memory wiping promise: language strings and explicit reveals can retain copies.
No reflection/debugger protection. Debug formats not specified by this contract
are not a security boundary. Revealing a value transfers responsibility to the
caller. Public fields holding raw data are forbidden. This module does not
validate required credentials or decide where they may be transmitted.
