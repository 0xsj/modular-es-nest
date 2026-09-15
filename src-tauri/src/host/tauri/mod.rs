pub(crate) mod preferences;
pub(crate) mod workbench;
pub(crate) mod workspace;

use std::path::Path;

use ::tauri::Manager;

pub(crate) use preferences::{CommandStore, Preferences, QueryStore};
pub(crate) use workbench::Workbench;
pub(crate) use workspace::Workspace;
pub(crate) use workspace::{
    CommandStore as WorkspaceCommandStore, QueryStore as WorkspaceQueryStore,
};

use crate::shared::errors::Failure;

/// The bound native facades root composes once the host knows its paths.
pub(crate) struct Facades {
    pub(crate) preferences: Preferences,
    pub(crate) workbench: Workbench,
    pub(crate) workspace: Workspace,
}

/// Starts the host. `compose` receives the application's config directory
/// and builds the facades; a composition failure aborts startup.
pub(crate) fn run(compose: impl FnOnce(&Path) -> Result<Facades, Failure> + Send + 'static) {
    ::tauri::Builder::default()
        .setup(move |app| {
            let config_dir = app.path().app_config_dir()?;
            let facades = compose(&config_dir)?;
            app.manage(facades.preferences);
            app.manage(facades.workbench);
            app.manage(facades.workspace);
            Ok(())
        })
        .invoke_handler(::tauri::generate_handler![
            preferences::preferences_read,
            preferences::preferences_list,
            preferences::preferences_replace,
            preferences::preferences_remove,
            preferences::preferences_resolve,
            workbench::workbench_snapshot_load,
            workbench::workbench_snapshot_save,
            workspace::workspace_read,
            workspace::workspace_list,
            workspace::workspace_register,
            workspace::workspace_rename,
            workspace::workspace_archive,
            workspace::workspace_restore,
            workspace::workspace_forget,
        ])
        .run(::tauri::generate_context!())
        .expect("could not start Atelier");
}
