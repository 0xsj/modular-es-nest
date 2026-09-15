//! Tauri-bound facade for the Workspace desktop transport. Every command
//! takes one raw JSON request document; the transport owns decoding and the
//! host owns only framework binding.
use crate::domains::workspace::app::{command, query};
use crate::domains::workspace::transport::desktop::{
    ForgetResponse, Handler, ListResponse, MutationResponse, Outcome, ReadResponse,
    RegisteredResponse,
};

pub(crate) type CommandStore = Box<dyn command::Store + Send + Sync>;
pub(crate) type QueryStore = Box<dyn query::Store + Send + Sync>;
pub(crate) type WorkspaceHandler = Handler<CommandStore, command::Discard, QueryStore>;

pub(crate) struct Workspace {
    handler: WorkspaceHandler,
}

impl Workspace {
    pub(crate) fn new(handler: WorkspaceHandler) -> Self {
        Self { handler }
    }
    pub(crate) fn read(&self, document: &str) -> Outcome<ReadResponse> {
        self.handler.read_document(document)
    }
    pub(crate) fn list(&self, document: &str) -> Outcome<ListResponse> {
        self.handler.list_document(document)
    }
    pub(crate) fn register(&self, document: &str) -> Outcome<RegisteredResponse> {
        self.handler.register_document(document)
    }
    pub(crate) fn rename(&self, document: &str) -> Outcome<MutationResponse> {
        self.handler.rename_document(document)
    }
    pub(crate) fn archive(&self, document: &str) -> Outcome<MutationResponse> {
        self.handler.archive_document(document)
    }
    pub(crate) fn restore(&self, document: &str) -> Outcome<MutationResponse> {
        self.handler.restore_document(document)
    }
    pub(crate) fn forget(&self, document: &str) -> Outcome<ForgetResponse> {
        self.handler.forget_document(document)
    }
}

#[tauri::command]
pub(crate) fn workspace_read(
    state: tauri::State<'_, Workspace>,
    document: String,
) -> Outcome<ReadResponse> {
    state.read(&document)
}

#[tauri::command]
pub(crate) fn workspace_list(
    state: tauri::State<'_, Workspace>,
    document: String,
) -> Outcome<ListResponse> {
    state.list(&document)
}

#[tauri::command]
pub(crate) fn workspace_register(
    state: tauri::State<'_, Workspace>,
    document: String,
) -> Outcome<RegisteredResponse> {
    state.register(&document)
}

#[tauri::command]
pub(crate) fn workspace_rename(
    state: tauri::State<'_, Workspace>,
    document: String,
) -> Outcome<MutationResponse> {
    state.rename(&document)
}

#[tauri::command]
pub(crate) fn workspace_archive(
    state: tauri::State<'_, Workspace>,
    document: String,
) -> Outcome<MutationResponse> {
    state.archive(&document)
}

#[tauri::command]
pub(crate) fn workspace_restore(
    state: tauri::State<'_, Workspace>,
    document: String,
) -> Outcome<MutationResponse> {
    state.restore(&document)
}

#[tauri::command]
pub(crate) fn workspace_forget(
    state: tauri::State<'_, Workspace>,
    document: String,
) -> Outcome<ForgetResponse> {
    state.forget(&document)
}
