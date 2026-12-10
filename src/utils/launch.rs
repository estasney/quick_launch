use crate::utils::task::Task;
use rfd::FileDialog;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn spawn_script_in_terminal(script_path: &Path) -> io::Result<()> {
    #[cfg(target_os = "linux")]
    {
        use std::process::Stdio;

        // Prefer whatever the user set; otherwise fall back.
        let term = std::env::var("TERMINAL").unwrap_or_else(|_| "x-terminal-emulator".into());

        // Most modern emulators accept -e <cmd …>.
        Command::new("setsid")
            .arg(&term)
            .args([
                "-e",
                "bash",
                "-c",
                &format!("{path}; exec bash", path = script_path.to_string_lossy()),
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?; // detached; don’t .wait()
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;

        // The child gets its own console window. The window stays open after this app exits.
        const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;

        let is_powershell_script = script_path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("ps1"));

        let mut command = if is_powershell_script {
            let mut command = Command::new("powershell");
            command.args(["-NoExit", "-File"]).arg(script_path);
            command
        } else {
            // cmd removes the outer pair of quotes. The inner pair protects spaces and `&`.
            let mut command = Command::new("cmd");
            command
                .arg("/K")
                .raw_arg(format!("\"\"{}\"\"", script_path.display()));
            command
        };
        command.creation_flags(CREATE_NEW_CONSOLE).spawn()?;
    }

    #[cfg(target_os = "macos")]
    {
        // Ask Terminal.app (or iTerm) via AppleScript.
        Command::new("osascript")
            .args([
                "-e",
                &format!(
                    "tell application \"Terminal\" to do script \"bash -c '{}; exec bash'\"",
                    script_path.replace('\'', "'\\''") // escape single quotes
                ),
            ])
            .spawn()?;
    }

    Ok(())
}

pub fn open_native_file_viewer(path: &Path) -> io::Result<()> {
    open::that(path)
}

/// Kick off a folder dialog in a background thread.
pub fn pick_folder_async() -> Task<Option<PathBuf>> {
    Task::spawn(|| FileDialog::new().pick_folder()) // blocking call in here
}
