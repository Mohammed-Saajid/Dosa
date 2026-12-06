use anyhow::{Context, Result, anyhow};
use dialoguer::Input;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct Config {
    pub code_editor: String,
    pub projects_dir: String,
    #[serde(default)]
    pub projects: Vec<String>,
}

impl Config {
    pub const DOSA_CONFIG_REL_PATH: &'static str = ".dosa/dosaconfig.toml";
    pub const DOSA_TODO_REL_DIR: &'static str = ".dosa/todos";

    pub fn load_config() -> Result<Config> {
        match Config::read_config_file() {
            Ok(value) => Ok(toml::from_str(&value)?),
            Err(_) => Config::new_config(None),
        }
    }

    #[cfg(test)]
    fn load_config_from(config_path: &Path) -> Result<Config> {
        match Config::read_config_file_from(config_path) {
            Ok(value) => Ok(toml::from_str(&value)?),
            Err(_) => Config::new_config_at(None, config_path),
        }
    }

    fn get_config_path() -> Result<PathBuf> {
        Ok(dirs::home_dir()
            .ok_or_else(|| anyhow!("Unable To Find Home Directory"))?
            .join(Config::DOSA_CONFIG_REL_PATH))
    }

    fn read_config_file() -> Result<String> {
        let config_path = Config::get_config_path()?;
        Config::read_config_file_from(&config_path)
    }

    fn read_config_file_from(config_path: &Path) -> Result<String> {
        fs::read_to_string(config_path).context("NO DOSA")
    }

    fn prompt(text: &str) -> Result<String> {
        Ok(Input::new().with_prompt(text).interact_text()?)
    }

    fn new_config(payload: Option<Config>) -> Result<Config> {
        let config_path = Config::get_config_path()?;
        Config::new_config_at(payload, &config_path)
    }

    fn new_config_at(payload: Option<Config>, config_path: &Path) -> Result<Config> {
        let config_struct = match payload {
            Some(config) => config,
            None => Config {
                code_editor: Config::prompt("Enter the default Code Editor")?,
                projects_dir: Config::prompt("Enter the Projects Directory")?,
                projects: Vec::new(),
            },
        };
        let config_toml = toml::to_string(&config_struct)?;
        Config::write_config_at(&config_toml, config_path)?;
        Ok(config_struct)
    }

    pub(crate) fn save_to(&self, config_path: &Path) -> Result<()> {
        let config_toml = toml::to_string(self).context("Failed to serialize configuration")?;
        Config::write_config_at(&config_toml, config_path)
    }

    fn write_config_at(config_str: &str, config_path: &Path) -> Result<()> {
        if let Some(parent_dir) = config_path.parent() {
            fs::create_dir_all(parent_dir)?;
        }
        fs::write(config_path, config_str)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env::temp_dir;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_test_dir(name: &str) -> PathBuf {
        let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = temp_dir().join(format!("dosa_test_{name}_{}_{id}", std::process::id()));
        fs::create_dir_all(&dir).expect("Failed to create temporary test directory");
        dir
    }

    #[test]
    fn config_round_trips_through_toml() {
        let config = Config {
            code_editor: "zed".to_owned(),
            projects_dir: "workspace".to_owned(),
            projects: Vec::new(),
        };

        let serialized = toml::to_string(&config).expect("config should serialize");
        let deserialized: Config = toml::from_str(&serialized).expect("config should deserialize");

        assert_eq!(deserialized, config);
    }

    #[test]
    fn config_deserialization_rejects_missing_fields() {
        let error = toml::from_str::<Config>("code_editor = \"zed\"\n")
            .expect_err("a missing projects_dir should be rejected");

        assert!(error.to_string().contains("projects_dir"));
    }

    #[test]
    fn config_deserialization_defaults_project_list_for_legacy_configs() -> Result<()> {
        let config: Config =
            toml::from_str("code_editor = \"zed\"\nprojects_dir = \"workspace\"\n")?;

        assert!(config.projects.is_empty());
        Ok(())
    }

    #[test]
    fn config_deserialization_rejects_malformed_toml() {
        let error = toml::from_str::<Config>("code_editor = [\n")
            .expect_err("malformed TOML should be rejected");

        assert!(!error.to_string().is_empty());
    }

    #[test]
    fn write_config_at_creates_parent_directories_and_writes_file() -> Result<()> {
        let base_dir = temp_test_dir("write_nested");
        let config_path = base_dir.join(".dosa").join("dosaconfig.toml");
        let config = Config {
            code_editor: "code".to_owned(),
            projects_dir: "projects".to_owned(),
            projects: Vec::new(),
        };
        let serialized = toml::to_string(&config)?;

        Config::write_config_at(&serialized, &config_path)?;

        assert!(config_path.is_file());
        let read_back: Config = toml::from_str(&fs::read_to_string(&config_path)?)?;
        assert_eq!(read_back, config);
        Ok(())
    }

    #[test]
    fn new_config_at_writes_payload_and_returns_it() -> Result<()> {
        let base_dir = temp_test_dir("new_config");
        let config_path = base_dir.join(".dosa").join("dosaconfig.toml");
        let config = Config {
            code_editor: "nvim".to_owned(),
            projects_dir: "src".to_owned(),
            projects: Vec::new(),
        };

        let created = Config::new_config_at(Some(config.clone()), &config_path)?;

        assert_eq!(created, config);
        let read_back: Config = toml::from_str(&fs::read_to_string(&config_path)?)?;
        assert_eq!(read_back, config);
        Ok(())
    }

    #[test]
    fn read_config_file_from_reads_existing_file() -> Result<()> {
        let base_dir = temp_test_dir("read_existing");
        let config_path = base_dir.join("dosaconfig.toml");
        fs::write(
            &config_path,
            "code_editor = \"vim\"\nprojects_dir = \"work\"\n",
        )?;

        let content = Config::read_config_file_from(&config_path)?;

        assert!(content.contains("code_editor"));
        assert!(content.contains("projects_dir"));
        Ok(())
    }

    #[test]
    fn read_config_file_from_reports_missing_file() {
        let base_dir = temp_test_dir("read_missing");
        let config_path = base_dir.join("missing").join("dosaconfig.toml");

        let error =
            Config::read_config_file_from(&config_path).expect_err("missing file should fail");

        assert!(error.to_string().contains("NO DOSA"));
    }

    #[test]
    fn load_config_from_loads_valid_config() -> Result<()> {
        let base_dir = temp_test_dir("load_valid");
        let config_path = base_dir.join("dosaconfig.toml");
        fs::write(
            &config_path,
            "code_editor = \"helix\"\nprojects_dir = \"repositories\"\n",
        )?;

        let loaded = Config::load_config_from(&config_path)?;

        assert_eq!(
            loaded,
            Config {
                code_editor: "helix".to_owned(),
                projects_dir: "repositories".to_owned(),
                projects: Vec::new(),
            }
        );
        Ok(())
    }

    #[test]
    fn load_config_from_rejects_invalid_saved_toml() -> Result<()> {
        let base_dir = temp_test_dir("load_invalid");
        let config_path = base_dir.join("dosaconfig.toml");
        fs::write(&config_path, "code_editor = \"zed\"\n")?;

        let error =
            Config::load_config_from(&config_path).expect_err("invalid saved config should fail");

        assert!(error.to_string().contains("projects_dir"));
        Ok(())
    }
}
