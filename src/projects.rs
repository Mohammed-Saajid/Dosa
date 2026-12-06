use anyhow::{Context, Result};
use dialoguer::{Confirm, FuzzySelect, theme::SimpleTheme};
use std::{
    fs,
    path::{Component, Path, PathBuf},
};

use crate::{core::config::Config, editors::Editor};

#[derive(Debug, Clone)]
pub struct Project {
    pub name: String,
    pub path: PathBuf,
}

pub fn discover_projects(projects_dir: &Path) -> Result<Vec<Project>> {
    let mut projects = Vec::new();

    for entry in fs::read_dir(&projects_dir)
        .with_context(|| format!("Failed to read {}", projects_dir.display()))?
    {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            let name = entry.file_name().to_string_lossy().to_string();

            projects.push(Project { name, path });
        }
    }

    projects.sort_by(|a, b| a.name.cmp(&b.name));

    Ok(projects)
}

pub fn synchronize_project_todos(
    projects_dir: &Path,
    todo_dir: &Path,
    config_path: &Path,
    config: &mut Config,
) -> Result<()> {
    synchronize_project_todos_with(projects_dir, todo_dir, config_path, config, |name| {
        Confirm::new()
            .with_prompt(format!("Delete todos for removed project '{name}'?"))
            .default(false)
            .interact()
            .context("Failed to read project todo deletion confirmation")
    })
}

fn synchronize_project_todos_with(
    projects_dir: &Path,
    todo_dir: &Path,
    config_path: &Path,
    config: &mut Config,
    mut confirm_delete: impl FnMut(&str) -> Result<bool>,
) -> Result<()> {
    fs::create_dir_all(projects_dir)
        .with_context(|| format!("Failed to create {}", projects_dir.display()))?;
    let projects = discover_projects(projects_dir)?;
    let project_names: Vec<String> = projects.into_iter().map(|project| project.name).collect();

    for name in &project_names {
        let project_todo_dir = project_todo_path(todo_dir, name)?;
        fs::create_dir_all(&project_todo_dir)
            .with_context(|| format!("Failed to create {}", project_todo_dir.display()))?;
        let todo_file = project_todo_dir.join("todo.toml");
        if !todo_file.exists() {
            fs::write(&todo_file, "todos = []\n")
                .with_context(|| format!("Failed to create {}", todo_file.display()))?;
        }
    }

    let current_projects: std::collections::HashSet<&str> =
        project_names.iter().map(String::as_str).collect();
    for name in &config.projects {
        if !current_projects.contains(name.as_str()) {
            let project_todo_dir = project_todo_path(todo_dir, name)?;
            if project_todo_dir.exists() && confirm_delete(name)? {
                if project_todo_dir.is_dir() {
                    fs::remove_dir_all(&project_todo_dir).with_context(|| {
                        format!("Failed to remove {}", project_todo_dir.display())
                    })?;
                } else {
                    fs::remove_file(&project_todo_dir).with_context(|| {
                        format!("Failed to remove {}", project_todo_dir.display())
                    })?;
                }
            }
        }
    }

    if config.projects != project_names {
        config.projects = project_names;
        config.save_to(config_path)?;
    }
    Ok(())
}

fn project_todo_path(todo_dir: &Path, project_name: &str) -> Result<PathBuf> {
    let mut components = Path::new(project_name).components();
    if !matches!(components.next(), Some(Component::Normal(_))) || components.next().is_some() {
        anyhow::bail!("Invalid project name in configuration: {project_name}");
    }
    Ok(todo_dir.join(project_name))
}

pub fn select_project(projects: &[Project]) -> Result<usize> {
    let project_names: Vec<&str> = projects
        .iter()
        .map(|project| project.name.as_str())
        .collect();

    let selection = FuzzySelect::with_theme(&SimpleTheme)
        .with_prompt("Type to Filter Projects")
        .default(0)
        .items(&project_names)
        .interact_opt()
        .context("Failed to read Selection Prompt")?;

    match selection {
        Some(index) => Ok(index),
        None => anyhow::bail!("Selection Cancelled by user"),
    }
}

pub fn create_project_dir(projects_dir: &Path, name: &str) -> Result<()> {
    let project_path = projects_dir.join(name);
    if project_path.exists() {
        anyhow::bail!(
            "Project Directory already exists: {}",
            project_path.display()
        );
    }
    fs::create_dir_all(&project_path)?;
    println!("Project Directory created at : {}", project_path.display());
    Ok(())
}

pub fn project_picker(projects_dir: &Path, config: &Config) -> Result<()> {
    let projects: Vec<Project> = discover_projects(projects_dir)?;

    if projects.is_empty() {
        println!("No projects found in {}", projects_dir.display());
        return Ok(());
    }

    let selection: usize = match select_project(&projects) {
        Ok(index) => index,
        Err(_) => {
            println!("No Project Selected");
            return Ok(());
        }
    };
    if let Some(editor) = Editor::from_str(&config.code_editor) {
        editor.launch(&projects[selection].path)
    } else {
        panic!(
            "{}",
            format!("Code Editor {} still not supported.", &config.code_editor)
        );
    }?;
    Ok(())
}

pub fn delete_project(projects_dir: &Path, name: &str) -> Result<()> {
    let project_path = projects_dir.join(name);
    if !project_path.exists() {
        anyhow::bail!(
            "Project Directory does not exist: {}",
            project_path.display()
        );
    }
    fs::remove_dir_all(&project_path)?;
    println!("Project Directory deleted at : {}", project_path.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "dosa_projects_test_{}_{}",
                std::process::id(),
                id
            ));
            fs::create_dir_all(&path).expect("temporary test directory should be created");
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).expect("temporary test directory should be removed");
        }
    }

    #[test]
    fn sync_creates_empty_todo_files_and_persists_sorted_project_names() -> Result<()> {
        let dir = TestDir::new();
        let projects_dir = dir.path().join("projects");
        let todo_dir = dir.path().join("todo");
        let config_path = dir.path().join(".dosa/dosaconfig.toml");
        let existing_todos = "todos = [{ id = 1, title = \"keep\", completed = false }]\n";
        fs::create_dir_all(projects_dir.join("zeta"))?;
        fs::create_dir_all(projects_dir.join("alpha"))?;
        fs::create_dir_all(todo_dir.join("alpha"))?;
        fs::write(todo_dir.join("alpha/todo.toml"), existing_todos)?;
        fs::write(projects_dir.join("not-a-project"), "ignored")?;
        let mut config = Config {
            code_editor: "vim".to_owned(),
            projects_dir: "projects".to_owned(),
            projects: Vec::new(),
        };

        synchronize_project_todos_with(
            &projects_dir,
            &todo_dir,
            &config_path,
            &mut config,
            |_| panic!("new projects should not prompt for deletion"),
        )?;

        assert_eq!(config.projects, ["alpha", "zeta"]);
        assert_eq!(
            fs::read_to_string(todo_dir.join("alpha/todo.toml"))?,
            existing_todos
        );
        assert_eq!(
            fs::read_to_string(todo_dir.join("zeta/todo.toml"))?,
            "todos = []\n"
        );
        let saved_config: Config = toml::from_str(&fs::read_to_string(&config_path)?)?;
        assert_eq!(saved_config.projects, config.projects);
        Ok(())
    }

    #[test]
    fn sync_creates_a_missing_projects_directory() -> Result<()> {
        let dir = TestDir::new();
        let projects_dir = dir.path().join("projects");
        let mut config = Config {
            code_editor: "vim".to_owned(),
            projects_dir: "projects".to_owned(),
            projects: Vec::new(),
        };

        synchronize_project_todos_with(
            &projects_dir,
            &dir.path().join("todo"),
            &dir.path().join("dosaconfig.toml"),
            &mut config,
            |_| panic!("there are no removed projects to confirm"),
        )?;

        assert!(projects_dir.is_dir());
        assert!(config.projects.is_empty());
        Ok(())
    }

    #[test]
    fn sync_keeps_removed_project_todos_when_deletion_is_declined() -> Result<()> {
        let dir = TestDir::new();
        let projects_dir = dir.path().join("projects");
        let todo_dir = dir.path().join("todo");
        let config_path = dir.path().join("dosaconfig.toml");
        let removed_todo_dir = todo_dir.join("removed");
        let saved_todos = "todos = [{ id = 1, title = \"keep\", completed = false }]\n";
        fs::create_dir_all(&projects_dir)?;
        fs::create_dir_all(&removed_todo_dir)?;
        fs::write(removed_todo_dir.join("todo.toml"), saved_todos)?;
        let mut config = Config {
            code_editor: "vim".to_owned(),
            projects_dir: "projects".to_owned(),
            projects: vec!["removed".to_owned()],
        };

        let mut prompted = Vec::new();
        synchronize_project_todos_with(
            &projects_dir,
            &todo_dir,
            &config_path,
            &mut config,
            |name| {
                prompted.push(name.to_owned());
                Ok(false)
            },
        )?;

        assert_eq!(prompted, ["removed"]);
        assert!(removed_todo_dir.join("todo.toml").is_file());
        assert!(config.projects.is_empty());
        let saved_config: Config = toml::from_str(&fs::read_to_string(&config_path)?)?;
        assert!(saved_config.projects.is_empty());

        fs::create_dir_all(projects_dir.join("removed"))?;
        synchronize_project_todos_with(
            &projects_dir,
            &todo_dir,
            &config_path,
            &mut config,
            |_| panic!("restored project should not prompt for deletion"),
        )?;
        assert_eq!(
            fs::read_to_string(removed_todo_dir.join("todo.toml"))?,
            saved_todos
        );
        Ok(())
    }

    #[test]
    fn sync_removes_removed_project_todos_when_deletion_is_confirmed() -> Result<()> {
        let dir = TestDir::new();
        let projects_dir = dir.path().join("projects");
        let todo_dir = dir.path().join("todo");
        let config_path = dir.path().join("dosaconfig.toml");
        let removed_todo_dir = todo_dir.join("removed");
        fs::create_dir_all(&projects_dir)?;
        fs::create_dir_all(&removed_todo_dir)?;
        fs::write(removed_todo_dir.join("todo.toml"), "todos = []\n")?;
        fs::write(todo_dir.join("global.toml"), "keep me")?;
        let mut config = Config {
            code_editor: "vim".to_owned(),
            projects_dir: "projects".to_owned(),
            projects: vec!["removed".to_owned()],
        };

        synchronize_project_todos_with(
            &projects_dir,
            &todo_dir,
            &config_path,
            &mut config,
            |name| {
                assert_eq!(name, "removed");
                Ok(true)
            },
        )?;

        assert!(!removed_todo_dir.exists());
        assert_eq!(fs::read_to_string(todo_dir.join("global.toml"))?, "keep me");
        assert!(config.projects.is_empty());
        Ok(())
    }

    #[test]
    fn sync_rejects_unsafe_stale_project_names() -> Result<()> {
        let dir = TestDir::new();
        let projects_dir = dir.path().join("projects");
        let todo_dir = dir.path().join("todo");
        fs::create_dir_all(&projects_dir)?;
        fs::create_dir_all(dir.path().join("outside"))?;
        let mut config = Config {
            code_editor: "vim".to_owned(),
            projects_dir: "projects".to_owned(),
            projects: vec!["../outside".to_owned()],
        };

        let error = synchronize_project_todos_with(
            &projects_dir,
            &todo_dir,
            &dir.path().join("dosaconfig.toml"),
            &mut config,
            |_| Ok(true),
        )
        .expect_err("unsafe project names should be rejected");

        assert!(error.to_string().contains("Invalid project name"));
        assert!(dir.path().join("outside").is_dir());
        Ok(())
    }
}
