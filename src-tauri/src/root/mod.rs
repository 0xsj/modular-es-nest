mod logging;
mod preferences;

pub(crate) fn run() {
    let log = match logging::console_logger() {
        Ok(log) => log,
        Err(_) => {
            eprintln!("atelier: diagnostic bootstrap unavailable");
            crate::host::tauri::run(preferences::compose);
            return;
        }
    };
    logging::run_logged(&log, || crate::host::tauri::run(preferences::compose));
}
