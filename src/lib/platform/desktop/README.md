# desktop

The Tauri-host adapter. `preferences.ts` implements the service-owned
`PreferencesTransport` port by invoking the five `preferences_*` commands with
one document string; the outcome envelope comes back as plain data and the
codecs validate it. `workbench.ts` implements restoration by invoking the
native JSON document commands, and `workspace.ts` bridges the Workspace
registry commands. `host.ts` detects the Tauri runtime for root. No SDK type
crosses a port; native failures reject and are classified by the consumer.
