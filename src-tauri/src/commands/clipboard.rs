use super::repo::{canonical, contained};
use std::{
    fs,
    path::{Path, PathBuf},
};
fn powershell(script: &str) -> Result<String, String> {
    #[cfg(windows)]
    {
        use base64::Engine;
        use std::{
            os::windows::process::CommandExt,
            process::{Command, Stdio},
        };
        let bytes: Vec<u8> = script.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
        let child = Command::new("powershell.exe")
            .args([
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-EncodedCommand",
                &encoded,
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .creation_flags(0x08000000)
            .spawn()
            .map_err(|e| e.to_string())?;
        let out = child.wait_with_output().map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).into_owned());
        }
        Ok(String::from_utf8_lossy(&out.stdout)
            .trim()
            .trim_start_matches('\u{feff}')
            .to_string())
    }
    #[cfg(not(windows))]
    {
        let _ = script;
        Err("文件剪贴板目前仅支持 Windows".into())
    }
}
#[tauri::command]
pub fn copy_file(root: String, path: String) -> Result<(), String> {
    let path = contained(&root, &path)?;
    powershell(&format!(
        "$ErrorActionPreference='Stop'; Set-Clipboard -LiteralPath '{}'",
        path.display().to_string().replace('\'', "''")
    ))
    .map(|_| ())
}
fn copy_tree(source: &Path, dest: &Path) -> Result<(), String> {
    let meta = fs::symlink_metadata(source).map_err(|e| e.to_string())?;
    if meta.file_type().is_symlink() {
        return Err("不复制符号链接".into());
    }
    if meta.is_dir() {
        fs::create_dir(dest).map_err(|e| e.to_string())?;
        for item in fs::read_dir(source).map_err(|e| e.to_string())? {
            let item = item.map_err(|e| e.to_string())?;
            copy_tree(&item.path(), &dest.join(item.file_name()))?;
        }
    } else {
        fs::copy(source, dest).map_err(|e| e.to_string())?;
    }
    Ok(())
}
fn unique_target(dir: &Path, name: &std::ffi::OsStr) -> PathBuf {
    let mut target = dir.join(name);
    let original = Path::new(name);
    let mut i = 1;
    while target.exists() {
        let stem = original.file_stem().unwrap_or(name).to_string_lossy();
        let ext = original
            .extension()
            .map(|s| format!(".{}", s.to_string_lossy()))
            .unwrap_or_default();
        target = dir.join(format!("{stem} ({i}){ext}"));
        i += 1;
    }
    target
}
#[tauri::command]
pub fn paste_files(root: String, path: String) -> Result<(), String> {
    let dir = if path.is_empty() {
        canonical(&root)?
    } else {
        contained(&root, &path)?
    };
    if !dir.is_dir() {
        return Err("请选择目标目录".into());
    }
    let json=powershell("$ErrorActionPreference='Stop'; [Console]::OutputEncoding=[System.Text.UTF8Encoding]::new($false); $items=@(Get-Clipboard -Format FileDropList | ForEach-Object { $_.FullName }); ConvertTo-Json -InputObject $items -Compress")?;
    let paths: Vec<String> = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    if paths.is_empty() {
        return Err("剪贴板中没有文件".into());
    }
    for source in paths {
        let source = canonical(&source)?;
        if dir.starts_with(&source) {
            return Err("不能将目录复制到自身".into());
        }
        let name = source.file_name().ok_or("无法复制根目录")?;
        if name.to_string_lossy().eq_ignore_ascii_case(".git") {
            return Err("不能粘贴 .git 目录".into());
        }
        copy_tree(&source, &unique_target(&dir, name))?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicate_names_preserve_original() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("hello.txt"), "original").unwrap();
        let target = unique_target(dir.path(), std::ffi::OsStr::new("hello.txt"));
        assert_eq!(target.file_name().unwrap(), "hello (1).txt");
        assert_eq!(
            fs::read_to_string(dir.path().join("hello.txt")).unwrap(),
            "original"
        );
    }
}
