//! Tauri-bound facade for the preferences desktop transport. Each command
//! takes the raw request document as one string and returns the outcome
//! envelope, which Tauri serializes with the transport's serde shapes.
use crate::domains::preferences::app::{command, command::Discard, query};
use crate::domains::preferences::transport::desktop::{
    Handler, ListResponse, Outcome, ReadResponse, RemoveResponse, ReplaceResponse, ResolveResponse,
};

/// Root chooses the adapter; the host only sees the ports.
pub(crate) type CommandStore = Box<dyn command::Store + Send + Sync>;
pub(crate) type QueryStore = Box<dyn query::Store + Send + Sync>;
pub(crate) type PreferencesHandler = Handler<CommandStore, Discard, QueryStore>;

pub(crate) struct Preferences {
    handler: PreferencesHandler,
}

impl Preferences {
    pub(crate) fn new(handler: PreferencesHandler) -> Self {
        Self { handler }
    }

    pub(crate) fn read(&self, document: &str) -> Outcome<ReadResponse> {
        self.handler.read_document(document)
    }

    pub(crate) fn list(&self, document: &str) -> Outcome<ListResponse> {
        self.handler.list_document(document)
    }

    pub(crate) fn replace(&self, document: &str) -> Outcome<ReplaceResponse> {
        self.handler.replace_document(document)
    }

    pub(crate) fn remove(&self, document: &str) -> Outcome<RemoveResponse> {
        self.handler.remove_document(document)
    }

    pub(crate) fn resolve(&self, document: &str) -> Outcome<ResolveResponse> {
        self.handler.resolve_document(document)
    }
}

#[tauri::command]
pub(crate) fn preferences_read(
    state: tauri::State<'_, Preferences>,
    document: String,
) -> Outcome<ReadResponse> {
    state.read(&document)
}

#[tauri::command]
pub(crate) fn preferences_list(
    state: tauri::State<'_, Preferences>,
    document: String,
) -> Outcome<ListResponse> {
    state.list(&document)
}

#[tauri::command]
pub(crate) fn preferences_replace(
    state: tauri::State<'_, Preferences>,
    document: String,
) -> Outcome<ReplaceResponse> {
    state.replace(&document)
}

#[tauri::command]
pub(crate) fn preferences_remove(
    state: tauri::State<'_, Preferences>,
    document: String,
) -> Outcome<RemoveResponse> {
    state.remove(&document)
}

#[tauri::command]
pub(crate) fn preferences_resolve(
    state: tauri::State<'_, Preferences>,
    document: String,
) -> Outcome<ResolveResponse> {
    state.resolve(&document)
}
