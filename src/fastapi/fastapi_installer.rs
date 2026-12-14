use anyhow::{bail, Result};

use crate::{
    dev_dependency_installer::ensure_venv_python,
    file_manager::run_command,
    project_info::{ProjectInfo, ProjectManager, Pyo3PythonManager},
};

const FASTAPI_BASE_DEPENDENCIES: &[&str] = &[
    "asyncpg",
    "camel-converter[pydantic]",
    "fastapi",
    "granian[pname,reload]",
    "httptools",
    "loguru",
    "orjson",
    "pwdlib[argon2]",
    "pydantic[email]",
    "pydantic-settings",
    "pyjwt",
    "python-multipart",
    "uvloop; sys_platform != 'win32'",
    "valkey",
];

const FASTAPI_BASE_DEV_DEPENDENCIES: &[&str] = &["httpx2", "pytest-xdist"];

pub fn install_fastapi_dependencies(project_info: &ProjectInfo) -> Result<()> {
    match project_info.project_manager {
        ProjectManager::Uv => uv_fastapi_dependency_installer(project_info)?,
        ProjectManager::Setuptools => setuptools_fastapi_dependency_installer(project_info)?,
        ProjectManager::Maturin => maturin_fastapi_dependency_installer(project_info)?,
    };

    Ok(())
}

fn uv_fastapi_dependency_installer(project_info: &ProjectInfo) -> Result<()> {
    let dependencies = FASTAPI_BASE_DEPENDENCIES.to_vec();
    let mut args = vec!["add"];
    args.extend(dependencies);
    run_command(
        "uv",
        &args,
        &project_info.base_dir(),
        "Failed to install FastAPI dependencies",
    )?;

    let dev_dependencies = FASTAPI_BASE_DEV_DEPENDENCIES.to_vec();
    let mut dev_args = vec!["add", "--group=dev"];
    dev_args.extend(dev_dependencies);
    run_command(
        "uv",
        &dev_args,
        &project_info.base_dir(),
        "Failed to install FastAPI dependencies",
    )?;

    Ok(())
}

fn setuptools_fastapi_dependency_installer(project_info: &ProjectInfo) -> Result<()> {
    let python_bin = ensure_venv_python(project_info)?;

    let mut args = vec!["-m", "pip", "install"];
    args.extend(FASTAPI_BASE_DEPENDENCIES);
    let base_dir = project_info.base_dir();
    run_command(
        &python_bin,
        &args,
        &base_dir,
        "Failed to install FastAPI dependencies",
    )?;
    let freeze = run_command(
        &python_bin,
        &["-m", "pip", "freeze"],
        &base_dir,
        "Failed to get pip freeze output",
    )?;

    std::fs::write(base_dir.join("requirements.txt"), freeze)?;

    let mut dev_args = vec!["-m", "pip", "install"];
    dev_args.extend(FASTAPI_BASE_DEV_DEPENDENCIES);
    run_command(
        &python_bin,
        &dev_args,
        &base_dir,
        "Failed to install FastAPI dev dependencies",
    )?;

    Ok(())
}

fn maturin_fastapi_dependency_installer(project_info: &ProjectInfo) -> Result<()> {
    if let Some(pyo3_python_manager) = &project_info.pyo3_python_manager {
        match pyo3_python_manager {
            Pyo3PythonManager::Uv => uv_fastapi_dependency_installer(project_info),
            Pyo3PythonManager::Setuptools => setuptools_fastapi_dependency_installer(project_info),
        }
    } else {
        bail!("No Python project manager provided for PyO3 project");
    }
}
