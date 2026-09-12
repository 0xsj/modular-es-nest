# native-clock handoff · 2026-09-11

Contract: `src-tauri/src/shared/clock/CONTRACT.md`, revision 1, unchanged.
State: complete after coordinator review and [batch integration](native-leaves-integrate.md).

System and immutable fixed wall clocks, with exact instant preservation.

Files: `src-tauri/src/shared/clock/mod.rs`, `tests.rs`, module README and this handoff. Coordinator additionally owns
manifest/foundation status and Rust shared-module registration. No dependency or
lockfile changes. No frontend source changes; existing frontend builds were run.

| Scenario | Evidence |
| --- | --- |
| C01 | fixed_preserves_instant_and_precision |
| C02 | independent_clocks |
| C03 | before_epoch |
| C04 | system_clock_smoke; review of SystemTime::now delegation |
| C05 | concurrent_fixed_reads; concrete_clocks_are_send_sync |
| C06 | Source/API review; stdlib SystemTime only, no scheduling |

## Checks

`python3 tools/work/verify_leaf.py clock`: formatting and standalone compile pass;
6 tests execute and pass. Integrated Cargo evidence is linked below.

## Review and limits

Coordinator inspected actual implementation and the scenario mapping: private
representation, no shared mutable state, no peer/domain/framework imports, no
extra APIs, no hidden effects beyond System's explicit wall-time read. Standard
library only. Tests were authored with implementation visibility, not a blind
oracle. No monotonic measurement, sleeping, advancement or scheduler. Pure domains receive timestamp values. IDs are not needed by these APIs.
