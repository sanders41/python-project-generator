mod cli;
mod config;
mod dev_dependency_installer;
mod file_manager;
mod github_actions;
mod licenses;
mod package_version;
mod project_generator;
mod project_info;
mod python_files;
mod rust_files;

#[cfg(feature = "fastapi")]
mod fastapi;
#[cfg(feature = "fastapi")]
mod utils;

use std::{fs::remove_dir_all, process::exit, time::Duration};

use anyhow::{anyhow, bail, Error, Result};
use clap::Parser;
use cli::ApplicationOrLib;
use colored::*;
use indicatif::{ProgressBar, ProgressStyle};

use crate::{
    cli::{Args, Command, Param},
    config::Config,
    dev_dependency_installer::{install_dev_dependencies, install_prek_hooks, update_prek_hooks},
    project_generator::generate_project,
    project_info::{get_project_info, ProjectInfo, ProjectManager},
    rust_files::cargo_add_pyo3,
};

#[cfg(feature = "fastapi")]
use crate::fastapi::{
    fastapi_files::generate_fastapi, fastapi_installer::install_fastapi_dependencies,
};

fn git_init(project_info: &ProjectInfo) -> Result<()> {
    let output = std::process::Command::new("git")
        .arg("init")
        .current_dir(project_info.base_dir())
        .output()
        .map_err(|e| anyhow!("Failed to run git: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("Failed to initialize git: {stderr}");
    }

    Ok(())
}

fn create(project_info: &ProjectInfo) -> Result<()> {
    generate_project(project_info)?;
    git_init(project_info)?;

    if matches!(project_info.project_manager, ProjectManager::Maturin) {
        cargo_add_pyo3(project_info)?;
    }

    #[cfg(feature = "fastapi")]
    if project_info.is_fastapi_project {
        install_fastapi_dependencies(project_info)?;
    }

    install_dev_dependencies(project_info)?;
    update_prek_hooks(project_info)?;
    install_prek_hooks(project_info)?;

    #[cfg(feature = "fastapi")]
    if project_info.is_fastapi_project {
        generate_fastapi(project_info)?;
    }

    Ok(())
}

fn print_error(err: Error) {
    eprintln!("\n{}", format!("{err:#}").red());
}

fn delete_slug(project_info: &ProjectInfo) -> Result<()> {
    let dir = &project_info.base_dir();

    if dir.exists() {
        remove_dir_all(dir)?;
    }

    Ok(())
}

fn main() {
    let args = Args::parse();
    match args.command {
        Command::Create { default } => {
            let project_info = match get_project_info(default) {
                Ok(pi) => pi,
                Err(e) => {
                    print_error(e);
                    exit(1);
                }
            };

            let create_result: Result<()>;
            if let Ok(progress_style) = ProgressStyle::with_template("{spinner:.green} {msg}") {
                let pb = ProgressBar::new_spinner();
                pb.enable_steady_tick(Duration::from_millis(80));
                pb.set_style(
                    progress_style.tick_strings(&["⣷", "⣯", "⣟", "⡿", "⢿", "⣻", "⣽", "⣾"]),
                );
                pb.set_message("Generating Project...");
                create_result = create(&project_info);
                pb.finish_and_clear();
            } else {
                create_result = create(&project_info);
            }

            match create_result {
                Ok(_) => {
                    let success_message = format!(
                        "\nProject created in the {} directory",
                        project_info.project_slug
                    );
                    println!("{}", success_message.green());
                }
                Err(e) => {
                    print_error(e);
                    if let Err(e) = delete_slug(&project_info) {
                        print_error(e);
                    };
                    exit(1);
                }
            };
        }
        Command::Config(config) => {
            let c = Config::default();
            let result = match config.param {
                Param::Creator { value } => c.set(|cfg| &mut cfg.creator, Some(value)),
                Param::ResetCreator => c.set(|cfg| &mut cfg.creator, None),
                Param::CreatorEmail { value } => c.set(|cfg| &mut cfg.creator_email, Some(value)),
                Param::ResetCreatorEmail => c.set(|cfg| &mut cfg.creator_email, None),
                Param::License { value } => c.set(|cfg| &mut cfg.license, Some(value)),
                Param::ResetLicense => c.set(|cfg| &mut cfg.license, None),
                Param::PythonVersion { value } => c.save_python_version(value),
                Param::ResetPythonVersion => c.set(|cfg| &mut cfg.python_version, None),
                Param::MinPythonVersion { value } => c.save_min_python_version(value),
                Param::ResetMinPythonVersion => c.set(|cfg| &mut cfg.min_python_version, None),
                Param::ProjectManager { value } => {
                    c.set(|cfg| &mut cfg.project_manager, Some(value))
                }
                Param::ResetProjectManager => c.set(|cfg| &mut cfg.project_manager, None),
                Param::Pyo3PythonManager { value } => {
                    c.set(|cfg| &mut cfg.pyo3_python_manager, Some(value))
                }
                Param::ResetPyo3PythonManager => c.set(|cfg| &mut cfg.pyo3_python_manager, None),
                Param::TypeChecker { value } => c.set(|cfg| &mut cfg.type_checker, Some(value)),
                Param::ResetTypeChecker => c.set(|cfg| &mut cfg.type_checker, None),
                Param::ApplicationOrLibrary { value } => c.set(
                    |cfg| &mut cfg.is_application,
                    Some(matches!(value, ApplicationOrLib::Application)),
                ),
                Param::ResetApplicationOrLibrary => c.set(|cfg| &mut cfg.is_application, None),
                Param::IsAsyncProject { value } => {
                    c.set(|cfg| &mut cfg.is_async_project, Some(value.into()))
                }
                Param::ResetIsAsyncProject => c.set(|cfg| &mut cfg.is_async_project, None),
                Param::GithubActionPythonTestVersions { value } => {
                    c.save_github_actions_python_test_versions(value)
                }
                Param::ResetGithubActionPythonTestVersions => {
                    c.set(|cfg| &mut cfg.github_actions_python_test_versions, None)
                }
                Param::MaxLineLength { value } => c.save_max_line_length(value),
                Param::ResetMaxLineLength => c.set(|cfg| &mut cfg.max_line_length, None),
                Param::UseDependabot { value } => {
                    c.set(|cfg| &mut cfg.use_dependabot, Some(value.into()))
                }
                Param::ResetUseDependabot => c.set(|cfg| &mut cfg.use_dependabot, None),
                Param::DependabotSchedule { value } => {
                    c.set(|cfg| &mut cfg.dependabot_schedule, Some(value))
                }
                Param::ResetDependabotSchedule => c.set(|cfg| &mut cfg.dependabot_schedule, None),
                Param::DependabotDay { value } => c.set(|cfg| &mut cfg.dependabot_day, Some(value)),
                Param::ResetDependabotDay => c.set(|cfg| &mut cfg.dependabot_day, None),
                Param::UseContinuousDeployment { value } => {
                    c.set(|cfg| &mut cfg.use_continuous_deployment, Some(value.into()))
                }
                Param::ResetUseContinuousDeployment => {
                    c.set(|cfg| &mut cfg.use_continuous_deployment, None)
                }
                Param::UseReleaseDrafter { value } => {
                    c.set(|cfg| &mut cfg.use_release_drafter, Some(value.into()))
                }
                Param::ResetUseReleaseDrafter => c.set(|cfg| &mut cfg.use_release_drafter, None),
                Param::UseMultiOsCi { value } => {
                    c.set(|cfg| &mut cfg.use_multi_os_ci, Some(value.into()))
                }
                Param::ResetUseMultiOsCi => c.set(|cfg| &mut cfg.use_multi_os_ci, None),
                Param::IncludeDocs { value } => {
                    c.set(|cfg| &mut cfg.include_docs, Some(value.into()))
                }
                Param::ResetIncludeDocs => c.set(|cfg| &mut cfg.include_docs, None),

                #[cfg(feature = "fastapi")]
                Param::IsFastapiProject { value } => {
                    c.set(|cfg| &mut cfg.is_fastapi_project, Some(value.into()))
                }

                #[cfg(feature = "fastapi")]
                Param::ResetIsFastapiProject => c.set(|cfg| &mut cfg.is_fastapi_project, None),

                Param::Reset => Config::reset(),
                Param::Show => c.show(),
            };

            if let Err(e) = result {
                print_error(e);
                exit(1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::project_info::{LicenseType, ProjectManager, TypeChecker};
    use super::*;
    use std::{fs::create_dir_all, path::PathBuf};
    use tmp_path::tmp_path;

    #[test]
    #[tmp_path]
    fn test_git_init() {
        let project_info = project_info_dummy(tmp_path);
        create_dir_all(project_info.base_dir()).unwrap();
        git_init(&project_info).unwrap();
        assert!(project_info.base_dir().join(".git").is_dir());
    }

    #[test]
    #[tmp_path]
    fn test_git_init_missing_dir_errors() {
        let project_info = project_info_dummy(tmp_path);
        assert!(git_init(&project_info).is_err());
    }

    #[test]
    #[tmp_path]
    fn test_delete_slug() {
        let project_info = project_info_dummy(tmp_path);
        let slug_dir = project_info.base_dir();
        create_dir_all(&slug_dir).unwrap();
        assert!(slug_dir.exists());
        delete_slug(&project_info).unwrap();
        assert!(!slug_dir.exists());
    }

    fn project_info_dummy(project_root_dir: PathBuf) -> ProjectInfo {
        ProjectInfo {
            project_name: "My project".to_string(),
            project_slug: "test-project".to_string(),
            source_dir: "my_project".to_string(),
            project_description: "This is a test".to_string(),
            creator: "Arthur Dent".to_string(),
            creator_email: "authur@heartofgold.com".to_string(),
            license: LicenseType::Mit,
            copyright_year: Some("2023".to_string()),
            version: "0.1.0".to_string(),
            python_version: "3.12".to_string(),
            min_python_version: "3.11".to_string(),
            project_manager: ProjectManager::Uv,
            pyo3_python_manager: None,
            type_checker: TypeChecker::Mypy,
            is_application: true,
            is_async_project: false,
            github_actions_python_test_versions: vec![
                "3.11".to_string(),
                "3.12".to_string(),
                "3.13".to_string(),
                "3.14".to_string(),
                "3.15".to_string(),
            ],
            max_line_length: 100,
            use_dependabot: true,
            dependabot_schedule: None,
            dependabot_day: None,
            use_continuous_deployment: true,
            use_release_drafter: true,
            use_multi_os_ci: true,
            include_docs: false,
            docs_info: None,
            project_root_dir: Some(project_root_dir),

            #[cfg(feature = "fastapi")]
            is_fastapi_project: false,
        }
    }
}
