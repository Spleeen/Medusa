// Date : 28/12/2026
// Installation directe depuis le binaire, sans extraction.
pub fn dispatch() -> bool {
    use std::{env, os::windows::process::CommandExt, process::Command};
    let exe = env::current_exe().unwrap();
    let restore = env::args().nth(1).as_deref() == Some("/restore");
    if !restore
        && !exe
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("Medusa ")
    {
        return false;
    }
    let shell = std::path::PathBuf::from(env::var_os("SystemRoot").unwrap())
        .join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    let res = Command::new(shell)
        .creation_flags(0x08000000)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "& ([scriptblock]::Create($env:MEDUSA_INSTALL))",
        ])
        .env("MEDUSA_INSTALL", include_str!("install.ps1"))
        .env("MEDUSA_SOURCE", exe)
        .env("MEDUSA_RESTORE", if restore { "1" } else { "0" })
        .status();
    std::process::exit(res.ok().and_then(|s| s.code()).unwrap_or(1))
}
