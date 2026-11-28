pub mod parse;
use std::{
    path::Path,
    process::{Command, Output},
};
pub fn output(root: &str, args: &[&str]) -> Result<Output, String> {
    let mut cmd = Command::new("git");
    cmd.arg("--no-pager")
        .args(["-c", "core.quotepath=false"])
        .args(args)
        .current_dir(Path::new(root))
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("LANG", "C")
        .env("LC_ALL", "C");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    log::debug!("git {:?}", args);
    cmd.output().map_err(|e| format!("无法执行 Git: {e}"))
}
pub fn run(root: &str, args: &[&str]) -> Result<String, String> {
    let out = output(root, args)?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}
