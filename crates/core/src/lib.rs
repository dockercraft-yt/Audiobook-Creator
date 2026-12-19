pub mod chapters;
pub mod encode;
pub mod model;
pub mod online;
pub mod probe;

/// Startet Hilfsprogramme (ffmpeg/ffprobe). Unter Windows ohne Konsolenfenster, sonst blitzt für jeden Aufruf ein schwarzes Fenster auf.
pub(crate) fn command(program: impl AsRef<std::ffi::OsStr>) -> std::process::Command {
    #[allow(unused_mut)]
    let mut c = std::process::Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}
