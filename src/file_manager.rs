use std::{
    ffi::OsStr,
    fs::File,
    io::prelude::*,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{anyhow, bail, Result};

use crate::project_info::ProjectInfo;

pub fn run_command(
    program: impl AsRef<OsStr>,
    args: &[&str],
    dir: &Path,
    failure: &str,
) -> Result<Vec<u8>> {
    let program = program.as_ref();
    let output = Command::new(program)
        .args(args)
        .current_dir(dir)
        .output()
        .map_err(|e| anyhow!("Failed to run {}: {e}", program.to_string_lossy()))?;

    if !output.status.success() {
        bail!("{failure}: {}", String::from_utf8_lossy(&output.stderr));
    }

    Ok(output.stdout)
}

pub fn save_file_with_content(file_path: &PathBuf, file_content: &str) -> Result<()> {
    let mut file = File::create(file_path)?;
    file.write_all(file_content.as_bytes())?;

    Ok(())
}

pub fn save_empty_src_file(project_info: &ProjectInfo, file_name: &str) -> Result<()> {
    let module = project_info.module_name();
    let file_path = project_info
        .base_dir()
        .join(format!("{}/{}", module, file_name));
    File::create(file_path)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tmp_path::tmp_path;

    #[test]
    #[tmp_path]
    fn test_run_command_missing_program_names_it() {
        let err = run_command("no-such-program-xyz", &[], &tmp_path, "Failed").unwrap_err();
        assert!(err
            .to_string()
            .starts_with("Failed to run no-such-program-xyz:"));
    }

    #[test]
    #[tmp_path]
    fn test_run_command_failure_includes_stderr() {
        let err = run_command("git", &["not-a-git-command"], &tmp_path, "Git failed").unwrap_err();
        let message = err.to_string();
        assert!(message.starts_with("Git failed: "));
        assert!(message.contains("not-a-git-command"));
    }

    #[test]
    #[tmp_path]
    fn test_run_command_returns_stdout() {
        let stdout = run_command("git", &["--version"], &tmp_path, "Failed").unwrap();
        assert!(String::from_utf8_lossy(&stdout).starts_with("git version"));
    }
}
