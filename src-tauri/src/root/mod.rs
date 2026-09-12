mod logging;
pub(crate) fn run() {
    let log = match logging::console_logger() {
        Ok(log) => log,
        Err(_) => {
            eprintln!("atelier: diagnostic bootstrap unavailable");
            crate::host::tauri::run();
            return;
        }
    };
    logging::run_logged(&log, crate::host::tauri::run);
}
