use std::{
    fmt::Display,
    fs::{create_dir_all, read_to_string, remove_file, rename, File},
    io::Write,
    path::{Path, PathBuf},
    rc::Rc,
};

use anyhow::{anyhow, bail, Result};
use colored::*;
use serde::{Deserialize, Serialize};

use crate::project_info::{
    is_valid_python_version, Day, DependabotSchedule, LicenseType, ProjectManager,
    Pyo3PythonManager, TypeChecker,
};

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Config {
    pub creator: Option<String>,
    pub creator_email: Option<String>,
    pub license: Option<LicenseType>,
    pub python_version: Option<String>,
    pub min_python_version: Option<String>,
    pub project_manager: Option<ProjectManager>,
    pub pyo3_python_manager: Option<Pyo3PythonManager>,
    pub type_checker: Option<TypeChecker>,
    pub is_async_project: Option<bool>,
    pub is_application: Option<bool>,
    pub github_actions_python_test_versions: Option<Vec<String>>,
    pub max_line_length: Option<u8>,
    pub use_dependabot: Option<bool>,
    pub dependabot_schedule: Option<DependabotSchedule>,
    pub dependabot_day: Option<Day>,
    pub use_continuous_deployment: Option<bool>,
    pub use_release_drafter: Option<bool>,
    pub use_multi_os_ci: Option<bool>,
    pub include_docs: Option<bool>,

    #[cfg(feature = "fastapi")]
    pub is_fastapi_project: Option<bool>,

    #[serde(skip)]
    config_dir: Rc<Option<PathBuf>>,
    #[serde(skip)]
    config_file_path: Rc<Option<PathBuf>>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            creator: None,
            creator_email: None,
            license: None,
            python_version: None,
            min_python_version: None,
            project_manager: None,
            pyo3_python_manager: None,
            type_checker: None,
            is_async_project: None,
            is_application: None,
            github_actions_python_test_versions: None,
            max_line_length: None,
            use_dependabot: None,
            dependabot_schedule: None,
            dependabot_day: None,
            use_continuous_deployment: None,
            use_release_drafter: None,
            use_multi_os_ci: None,
            include_docs: None,
            config_dir: config_dir(),
            config_file_path: config_file_path(),

            #[cfg(feature = "fastapi")]
            is_fastapi_project: None,
        }
    }
}

impl Config {
    pub fn load_config(&self) -> Result<Self> {
        if let Some(config_file) = &*self.config_file_path {
            if config_file.exists() {
                let config_str = read_to_string(config_file).map_err(|e| {
                    anyhow!("Unable to read config file {}: {e}", config_file.display())
                })?;
                let config = serde_json::from_str::<Self>(&config_str).map_err(|e| {
                    anyhow!(
                        "Unable to read config file {}: {e}. Fix the file or run `python-project config reset`",
                        config_file.display()
                    )
                })?;
                return Ok(Self {
                    config_dir: Rc::clone(&self.config_dir),
                    config_file_path: Rc::clone(&self.config_file_path),
                    ..config
                });
            }
        };

        Ok(Self::default())
    }

    pub fn reset() -> Result<()> {
        let config = Self::default();
        config.save()?;

        Ok(())
    }

    pub fn save(&self) -> Result<()> {
        match &*self.config_dir {
            Some(c) => {
                if !c.exists() {
                    create_dir_all(c)?;
                }

                match &*self.config_file_path {
                    Some(c) => {
                        let tmp_path = c.with_extension("json.tmp");
                        let content = serde_json::to_string_pretty(self)?;
                        write_then_rename(&tmp_path, c, &content).inspect_err(|_| {
                            let _ = remove_file(&tmp_path);
                        })?;
                    }
                    None => {
                        bail!("Error saving config file");
                    }
                }
            }
            None => {
                bail!("Error saving config file");
            }
        }

        Ok(())
    }

    pub fn save_python_version(&self, value: String) -> Result<()> {
        if !is_valid_python_version(&value) {
            bail!("{value} is not a valid Python Version");
        }
        self.set(|config| &mut config.python_version, Some(value))
    }

    pub fn save_min_python_version(&self, value: String) -> Result<()> {
        if !is_valid_python_version(&value) {
            bail!("{value} is not a valid Python Version");
        }
        self.set(|config| &mut config.min_python_version, Some(value))
    }

    pub fn save_github_actions_python_test_versions(&self, value: String) -> Result<()> {
        let versions = value
            .replace([' ', '"'], "")
            .split(',')
            .map(|s| s.to_string())
            .collect::<Vec<String>>();

        for version in &versions {
            if !is_valid_python_version(version) {
                bail!(format!("{} is not a valid Python Version", version));
            }
        }

        self.set(
            |config| &mut config.github_actions_python_test_versions,
            Some(versions),
        )
    }

    pub fn save_max_line_length(&self, value: u8) -> Result<()> {
        if value == 0 {
            bail!("0 is not a valid line length");
        }
        self.set(|config| &mut config.max_line_length, Some(value))
    }

    pub fn set<F, T>(&self, func: F, value: Option<T>) -> Result<()>
    where
        F: FnOnce(&mut Self) -> &mut Option<T>,
    {
        let mut config = self.load_config()?;
        let field = func(&mut config);
        *field = value;
        config.save()?;

        Ok(())
    }

    pub fn show(&self) -> Result<()> {
        let config = self.load_config()?;
        print_config_value("Creator", &config.creator);
        print_config_value("Creator Email", &config.creator_email);
        print_config_value("License", &config.license);
        print_config_value("Python Version", &config.python_version);
        print_config_value("Min Python Version", &config.min_python_version);

        let is_application_label = "Application or Library";
        if let Some(is_application) = config.is_application {
            if is_application {
                println!("{}: application", is_application_label.blue());
            } else {
                println!("{}: lib", is_application_label.blue());
            }
        } else {
            println!("{}: null", is_application_label.blue());
        }

        let gha_python_label = "Python Versions for Github Actions Testing";
        if let Some(gha_python) = config.github_actions_python_test_versions {
            let gha_python_str = gha_python.join(", ");
            println!("{}: {gha_python_str}", gha_python_label.blue());
        } else {
            println!("{}: null", gha_python_label.blue());
        }

        print_config_value("Project Manager", &config.project_manager);
        print_config_value("PyO3 Python Manager", &config.pyo3_python_manager);
        print_config_value("Type Checker", &config.type_checker);
        print_config_value("Async Project", &config.is_async_project);
        print_config_value("Max Line Length", &config.max_line_length);
        print_config_value("Use Dependabot", &config.use_dependabot);
        print_config_value("Dependabot Schedule", &config.dependabot_schedule);
        print_config_value("Dependabot Day", &config.dependabot_day);
        print_config_value(
            "Use Continuous Deployment",
            &config.use_continuous_deployment,
        );
        print_config_value("Use Release Drafter", &config.use_release_drafter);
        print_config_value("Use Multi OS CI", &config.use_multi_os_ci);
        print_config_value("Include Docs", &config.include_docs);

        #[cfg(feature = "fastapi")]
        print_config_value("FastAPI Project", &config.is_fastapi_project);

        Ok(())
    }
}

fn write_then_rename(tmp_path: &Path, path: &Path, content: &str) -> std::io::Result<()> {
    let mut tmp_file = File::create(tmp_path)?;
    tmp_file.write_all(content.as_bytes())?;
    tmp_file.sync_all()?;
    rename(tmp_path, path)
}

fn config_dir() -> Rc<Option<PathBuf>> {
    let config_dir: Option<PathBuf> = dirs::config_dir();

    if let Some(mut c) = config_dir {
        c.push("python-project-generator");
        return Rc::new(Some(c));
    }

    Rc::new(None)
}

fn config_file_path() -> Rc<Option<PathBuf>> {
    if let Some(c) = &config_dir().as_ref() {
        let mut c = c.clone();
        c.push("config.json");
        return Rc::new(Some(c));
    };

    Rc::new(None)
}

fn print_config_value<T: Display>(label: &str, value: &Option<T>) {
    if let Some(v) = value {
        println!("{}: {}", label.blue(), v);
    } else {
        println!("{}: null", label.blue());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tmp_path::tmp_path;

    #[tmp_path]
    fn mock_config() -> Config {
        tmp_path.push("python-project-generator");
        let config_dir = tmp_path.clone();
        create_dir_all(&config_dir).unwrap();
        tmp_path.push("config.json");
        let config_file_path = tmp_path;

        let config = Config {
            config_dir: Some(config_dir).into(),
            config_file_path: Some(config_file_path).into(),
            ..Default::default()
        };

        config.save().unwrap();

        config
    }

    #[test]
    fn test_config_dir() {
        let config_dir = config_dir();
        assert_ne!(config_dir, Rc::new(None));
        let config = config_dir.as_ref().as_ref().unwrap();

        let last = config.file_name();
        assert_ne!(last, None);
        assert_eq!(last.unwrap(), "python-project-generator");
    }

    #[test]
    fn test_config_file_path() {
        let config_file_path = config_file_path();
        assert_ne!(config_file_path, Rc::new(None));
        let mut config = config_file_path.as_ref().as_ref().unwrap().clone();

        let last = config.file_name();
        assert_ne!(last, None);
        assert_eq!(last.unwrap(), "config.json");

        config.pop();
        let dir = config.file_name();
        assert_ne!(dir, None);
        assert_eq!(dir.unwrap(), "python-project-generator");
    }

    #[test]
    fn test_save_and_load_config() {
        let mut config = mock_config();
        config.creator = Some("Some Person".to_string());
        config.creator_email = Some("someone@email.com".to_string());
        config.save().unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result, config);
    }

    #[test]
    fn test_failed_save_keeps_existing_config() {
        let mut config = mock_config();
        config.creator = Some("Some Person".to_string());
        config.save().unwrap();
        let config_file = config.config_file_path.as_ref().as_ref().unwrap();
        let saved = read_to_string(config_file).unwrap();
        create_dir_all(config_file.with_extension("json.tmp")).unwrap();

        config.creator = Some("Someone Else".to_string());
        assert!(config.save().is_err());
        assert_eq!(read_to_string(config_file).unwrap(), saved);
    }

    #[test]
    fn test_failed_save_removes_tmp_file() {
        let config = mock_config();
        let config_file = config.config_file_path.as_ref().as_ref().unwrap();
        remove_file(config_file).unwrap();
        create_dir_all(config_file.join("blocker")).unwrap();

        assert!(config.save().is_err());
        assert!(!config_file.with_extension("json.tmp").exists());
    }

    #[test]
    fn test_invalid_config_is_not_overwritten() {
        let config = mock_config();
        let config_file = config.config_file_path.as_ref().as_ref().unwrap();
        let invalid = r#"{"creator": "Some Person", "project_manager": "Poetry"}"#;
        std::fs::write(config_file, invalid).unwrap();

        assert!(config.load_config().is_err());
        assert!(config
            .set(
                |c| &mut c.creator_email,
                Some("someone@email.com".to_string())
            )
            .is_err());
        assert_eq!(read_to_string(config_file).unwrap(), invalid);
    }

    #[test]
    fn test_save_creator() {
        let config = mock_config();
        let expected = "Some Person".to_string();
        config
            .set(|c| &mut c.creator, Some(expected.clone()))
            .unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.creator, Some(expected));
    }

    #[test]
    fn test_reset_creator() {
        let config = mock_config();
        config
            .set(|c| &mut c.creator, Some("Some Person".to_string()))
            .unwrap();
        config.set(|c| &mut c.creator, None).unwrap();
        let result = config.load_config().unwrap();

        assert!(result.creator.is_none());
    }

    #[test]
    fn test_save_creator_email() {
        let config = mock_config();
        let expected = "someone@email.com".to_string();
        config
            .set(|c| &mut c.creator_email, Some(expected.clone()))
            .unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.creator_email, Some(expected));
    }

    #[test]
    fn test_reset_creator_email() {
        let config = mock_config();
        config
            .set(
                |c| &mut c.creator_email,
                Some("someone@email.com".to_string()),
            )
            .unwrap();
        config.set(|c| &mut c.creator_email, None).unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.creator_email, None);
    }

    #[test]
    fn test_save_license() {
        let config = mock_config();
        let expected = LicenseType::Apache2;
        config
            .set(|c| &mut c.license, Some(expected.clone()))
            .unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.license, Some(expected));
    }

    #[test]
    fn test_reset_license() {
        let config = mock_config();
        config
            .set(|c| &mut c.license, Some(LicenseType::Apache2))
            .unwrap();
        config.set(|c| &mut c.license, None).unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.license, None);
    }

    #[test]
    fn test_save_python_version() {
        let config = mock_config();
        let expected = "3.12".to_string();
        config.save_python_version(expected.clone()).unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.python_version, Some(expected));
    }

    #[test]
    fn test_save_python_version_invalid() {
        let config = mock_config();

        assert!(config.save_python_version("3.x".to_string()).is_err());
        assert_eq!(config.load_config().unwrap().python_version, None);
    }

    #[test]
    fn test_reset_python_version() {
        let config = mock_config();
        config.save_python_version("3.12".to_string()).unwrap();
        config.set(|c| &mut c.python_version, None).unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.python_version, None);
    }

    #[test]
    fn test_save_min_python_version() {
        let config = mock_config();
        let expected = "3.12".to_string();
        config.save_min_python_version(expected.clone()).unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.min_python_version, Some(expected));
    }

    #[test]
    fn test_save_min_python_version_invalid() {
        let config = mock_config();

        assert!(config.save_min_python_version("3".to_string()).is_err());
        assert_eq!(config.load_config().unwrap().min_python_version, None);
    }

    #[test]
    fn test_reset_min_python_version() {
        let config = mock_config();
        config.save_min_python_version("3.12".to_string()).unwrap();
        config.set(|c| &mut c.min_python_version, None).unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.min_python_version, None);
    }

    #[test]
    fn test_save_project_manager() {
        let config = mock_config();
        let expected = ProjectManager::Maturin;
        config
            .set(|c| &mut c.project_manager, Some(expected.clone()))
            .unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.project_manager, Some(expected));
    }

    #[test]
    fn test_reset_project_manager() {
        let config = mock_config();
        config
            .set(|c| &mut c.project_manager, Some(ProjectManager::Maturin))
            .unwrap();
        config.set(|c| &mut c.project_manager, None).unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.project_manager, None);
    }

    #[test]
    fn test_save_pyo3_python_manger() {
        let config = mock_config();
        let expected = Pyo3PythonManager::Uv;
        config
            .set(|c| &mut c.pyo3_python_manager, Some(expected.clone()))
            .unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.pyo3_python_manager, Some(expected));
    }

    #[test]
    fn test_reset_pyo3_project_manager() {
        let config = mock_config();
        config
            .set(|c| &mut c.pyo3_python_manager, Some(Pyo3PythonManager::Uv))
            .unwrap();
        config.set(|c| &mut c.pyo3_python_manager, None).unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.pyo3_python_manager, None);
    }

    #[test]
    fn test_save_is_async_project() {
        let config = mock_config();
        let expected = true;
        config
            .set(|c| &mut c.is_async_project, Some(expected))
            .unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.is_async_project, Some(expected));
    }

    #[test]
    fn test_reset_is_async_project() {
        let config = mock_config();
        config.set(|c| &mut c.is_async_project, Some(true)).unwrap();
        config.set(|c| &mut c.is_async_project, None).unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.is_async_project, None);
    }

    #[test]
    fn test_save_is_application() {
        let config = mock_config();
        let expected = false;
        config
            .set(|c| &mut c.is_application, Some(expected))
            .unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.is_application, Some(expected));
    }

    #[test]
    fn test_reset_is_application() {
        let config = mock_config();
        config.set(|c| &mut c.is_application, Some(false)).unwrap();
        config.set(|c| &mut c.is_application, None).unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.is_application, None);
    }

    #[test]
    fn test_save_github_actions_python_test_versions() {
        let config = mock_config();
        let expected = vec!["3.11".to_string(), "3.12".to_string()];
        config
            .save_github_actions_python_test_versions("3.11, 3.12".to_string())
            .unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.github_actions_python_test_versions, Some(expected));
    }

    #[test]
    fn test_save_github_actions_python_test_versions_strips_quotes() {
        let config = mock_config();
        let expected = vec!["3.11".to_string(), "3.12".to_string()];
        config
            .save_github_actions_python_test_versions(r#""3.11", "3.12""#.to_string())
            .unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.github_actions_python_test_versions, Some(expected));
    }

    #[test]
    fn test_reset_github_actions_python_test_versions() {
        let config = mock_config();
        config
            .save_github_actions_python_test_versions("3.11, 3.12".to_string())
            .unwrap();
        config
            .set(|c| &mut c.github_actions_python_test_versions, None)
            .unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.github_actions_python_test_versions, None);
    }

    #[test]
    fn test_save_max_line_length() {
        let config = mock_config();
        let expected = 42;
        config.save_max_line_length(expected).unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.max_line_length, Some(expected));
    }

    #[test]
    fn test_save_max_line_length_zero() {
        let config = mock_config();

        assert!(config.save_max_line_length(0).is_err());
        assert_eq!(config.load_config().unwrap().max_line_length, None);
    }

    #[test]
    fn test_reset_max_line_length() {
        let config = mock_config();
        config.save_max_line_length(42).unwrap();
        config.set(|c| &mut c.max_line_length, None).unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.max_line_length, None);
    }

    #[test]
    fn test_save_use_dependabot() {
        let config = mock_config();
        let expected = false;
        config
            .set(|c| &mut c.use_dependabot, Some(expected))
            .unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.use_dependabot, Some(expected));
    }

    #[test]
    fn test_reset_use_dependabot() {
        let config = mock_config();
        config.set(|c| &mut c.use_dependabot, Some(false)).unwrap();
        config.set(|c| &mut c.use_dependabot, None).unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.use_dependabot, None);
    }

    #[test]
    fn test_save_dependabot_schedule() {
        let config = mock_config();
        let expected = DependabotSchedule::Weekly;
        config
            .set(|c| &mut c.dependabot_schedule, Some(expected.clone()))
            .unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.dependabot_schedule, Some(expected));
    }

    #[test]
    fn test_reset_dependabot_schedule() {
        let config = mock_config();
        config
            .set(
                |c| &mut c.dependabot_schedule,
                Some(DependabotSchedule::Weekly),
            )
            .unwrap();
        config.set(|c| &mut c.dependabot_schedule, None).unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.dependabot_schedule, None);
    }

    #[test]
    fn test_save_dependabot_day() {
        let config = mock_config();
        let expected = Day::Monday;
        config
            .set(|c| &mut c.dependabot_day, Some(expected.clone()))
            .unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.dependabot_day, Some(expected));
    }

    #[test]
    fn test_reset_dependabot_day() {
        let config = mock_config();
        config
            .set(|c| &mut c.dependabot_day, Some(Day::Tuesday))
            .unwrap();
        config.set(|c| &mut c.dependabot_day, None).unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.dependabot_day, None);
    }

    #[test]
    fn test_save_use_continuous_deployment() {
        let config = mock_config();
        let expected = false;
        config
            .set(|c| &mut c.use_continuous_deployment, Some(expected))
            .unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.use_continuous_deployment, Some(expected));
    }

    #[test]
    fn test_reset_use_continuous_deployment() {
        let config = mock_config();
        config
            .set(|c| &mut c.use_continuous_deployment, Some(false))
            .unwrap();
        config
            .set(|c| &mut c.use_continuous_deployment, None)
            .unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.use_continuous_deployment, None);
    }

    #[test]
    fn test_save_use_release_drafter() {
        let config = mock_config();
        let expected = false;
        config
            .set(|c| &mut c.use_release_drafter, Some(expected))
            .unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.use_release_drafter, Some(expected));
    }

    #[test]
    fn test_reset_use_release_drafter() {
        let config = mock_config();
        config
            .set(|c| &mut c.use_release_drafter, Some(false))
            .unwrap();
        config.set(|c| &mut c.use_release_drafter, None).unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.use_release_drafter, None);
    }

    #[test]
    fn test_save_use_multi_os_ci() {
        let config = mock_config();
        let expected = false;
        config
            .set(|c| &mut c.use_multi_os_ci, Some(expected))
            .unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.use_multi_os_ci, Some(expected));
    }

    #[test]
    fn test_reset_use_multi_os_ci() {
        let config = mock_config();
        config.set(|c| &mut c.use_multi_os_ci, Some(false)).unwrap();
        config.set(|c| &mut c.use_multi_os_ci, None).unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.use_multi_os_ci, None);
    }

    #[test]
    fn test_save_include_docs() {
        let config = mock_config();
        let expected = true;
        config.set(|c| &mut c.include_docs, Some(expected)).unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.include_docs, Some(expected));
    }

    #[test]
    fn test_reset_include_docs() {
        let config = mock_config();
        config.set(|c| &mut c.include_docs, Some(true)).unwrap();
        config.set(|c| &mut c.include_docs, None).unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.include_docs, None);
    }

    #[cfg(feature = "fastapi")]
    #[test]
    fn test_save_is_fastapi_project() {
        let config = mock_config();
        let expected = true;
        config
            .set(|c| &mut c.is_fastapi_project, Some(expected))
            .unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.is_fastapi_project, Some(expected));
    }

    #[cfg(feature = "fastapi")]
    #[test]
    fn test_reset_is_fastapi_project() {
        let config = mock_config();
        config
            .set(|c| &mut c.is_fastapi_project, Some(true))
            .unwrap();
        config.set(|c| &mut c.is_fastapi_project, None).unwrap();
        let result = config.load_config().unwrap();

        assert_eq!(result.is_fastapi_project, None);
    }
}
