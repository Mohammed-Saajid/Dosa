use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Component, Path, PathBuf},
};

use crate::{
    cli::main_struct::TodoCommands,
    core::{config::Config, todos},
};

const GLOBAL_FILE: &str = "todo.toml";
const PROJECT_FILE_SUFFIX: &str = "_todo.toml";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Todo {
    pub id: u64,
    pub title: String,
    pub completed: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct TodoStore {
    #[serde(default)]
    todos: Vec<Todo>,
}

// Helper to extract the global path
fn get_todo_dir() -> Result<PathBuf> {
    dirs::home_dir()
        .map(|path| path.join(Config::DOSA_TODO_REL_DIR))
        .context("Unable to Find Todo Directory")
}
fn get_global_todo_path() -> Result<PathBuf> {
    Ok(get_todo_dir()?.join(GLOBAL_FILE))
}

pub(crate) fn project_todo_path(todo_dir: &Path, project_name: &str) -> Result<PathBuf> {
    let mut components = Path::new(project_name).components();
    if !matches!(components.next(), Some(Component::Normal(_))) || components.next().is_some() {
        anyhow::bail!("Invalid project name in configuration: {project_name}");
    }
    Ok(todo_dir.join(format!("{project_name}{PROJECT_FILE_SUFFIX}")))
}

pub fn add_global(title: &str) -> Result<()> {
    add(&get_global_todo_path()?, title)
}

pub fn add_project(todo_path: &Path, title: &str) -> Result<()> {
    add(todo_path, title)
}

pub fn list_global() -> Result<()> {
    list(&get_global_todo_path()?)
}

pub fn list_project(todo_path: &Path) -> Result<()> {
    list(todo_path)
}

pub fn complete_global(id: u64) -> Result<()> {
    complete(&get_global_todo_path()?, id)
}

pub fn complete_project(todo_path: &Path, id: u64) -> Result<()> {
    complete(todo_path, id)
}

pub fn remove_global(id: u64) -> Result<()> {
    remove(&get_global_todo_path()?, id)
}

pub fn remove_project(todo_path: &Path, id: u64) -> Result<()> {
    remove(todo_path, id)
}

fn add(path: &Path, title: &str) -> Result<()> {
    let title = title.trim();
    if title.is_empty() {
        bail!("Todo title cannot be empty");
    }
    let mut store = load(path)?;
    let id = store.todos.iter().map(|todo| todo.id).max().unwrap_or(0) + 1;
    store.todos.push(Todo {
        id,
        title: title.to_owned(),
        completed: false,
    });
    save(path, &store)?;
    println!("Added todo #{id}: {title}");
    Ok(())
}

fn list(path: &Path) -> Result<()> {
    let store = load(path)?;
    if store.todos.is_empty() {
        println!("No todos found.");
        return Ok(());
    }
    for todo in store.todos {
        let marker = if todo.completed { "x" } else { " " };
        println!("#{:<3} [{}] {}", todo.id, marker, todo.title);
    }
    Ok(())
}

fn complete(path: &Path, id: u64) -> Result<()> {
    let mut store = load(path)?;
    let todo = store
        .todos
        .iter_mut()
        .find(|todo| todo.id == id)
        .with_context(|| format!("Todo #{id} does not exist"))?;
    todo.completed = true;
    save(path, &store)?;
    println!("Completed todo #{id}");
    Ok(())
}

fn remove(path: &Path, id: u64) -> Result<()> {
    let mut store = load(path)?;
    let original_len = store.todos.len();
    store.todos.retain(|todo| todo.id != id);
    if store.todos.len() == original_len {
        bail!("Todo #{id} does not exist");
    }
    save(path, &store)?;
    println!("Removed todo #{id}");
    Ok(())
}

fn load(path: &Path) -> Result<TodoStore> {
    if !path.exists() {
        return Ok(TodoStore::default());
    }
    let content =
        fs::read_to_string(path).with_context(|| format!("Failed to read {}", path.display()))?;
    toml::from_str(&content).with_context(|| format!("Invalid todo file: {}", path.display()))
}

fn save(path: &Path, store: &TodoStore) -> Result<()> {
    let content = toml::to_string_pretty(store).context("Failed to serialize todos")?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create {}", parent.display()))?;
    }
    fs::write(path, content).with_context(|| format!("Failed to write {}", path.display()))
}

pub fn handle_todo(
    command: TodoCommands,
    project: Option<String>,
    projects_dir: &Path,
) -> Result<()> {
    let project_path = project.as_ref().map(|name| projects_dir.join(name));
    if let Some(path) = &project_path
        && !path.is_dir()
    {
        anyhow::bail!("Project directory does not exist: {}", path.display());
    }
    let todo_dir = get_todo_dir()?;
    let todo_path = project
        .as_deref()
        .map(|name| project_todo_path(&todo_dir, name))
        .transpose()?;

    match (command, todo_path) {
        (TodoCommands::Add { title }, None) => todos::add_global(&title),
        (TodoCommands::List, None) => todos::list_global(),
        (TodoCommands::Complete { id }, None) => todos::complete_global(id),
        (TodoCommands::Remove { id }, None) => todos::remove_global(id),
        (TodoCommands::Add { title }, Some(path)) => todos::add_project(&path, &title),
        (TodoCommands::List, Some(path)) => todos::list_project(&path),
        (TodoCommands::Complete { id }, Some(path)) => todos::complete_project(&path, id),
        (TodoCommands::Remove { id }, Some(path)) => todos::remove_project(&path, id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        sync::atomic::{AtomicU64, Ordering},
    };

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("dosa_todos_test_{}_{}", std::process::id(), id));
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
    fn missing_file_loads_as_empty_store_and_lists_successfully() -> Result<()> {
        let dir = TestDir::new();
        let path = dir.path().join(GLOBAL_FILE);

        assert!(load(&path)?.todos.is_empty());
        list(&path)?;
        assert!(!path.exists());
        Ok(())
    }

    #[test]
    fn add_trims_titles_and_allocates_ids_after_the_current_maximum() -> Result<()> {
        let dir = TestDir::new();
        let path = dir.path().join(GLOBAL_FILE);

        add(&path, "  first task  ")?;
        add(&path, "second task")?;
        remove(&path, 1)?;
        add(&path, "third task")?;

        let store = load(&path)?;
        assert_eq!(
            store
                .todos
                .iter()
                .map(|todo| (todo.id, todo.title.as_str(), todo.completed))
                .collect::<Vec<_>>(),
            vec![(2, "second task", false), (3, "third task", false)]
        );
        Ok(())
    }

    #[test]
    fn add_rejects_empty_or_whitespace_titles_without_writing_a_file() {
        let dir = TestDir::new();
        let path = dir.path().join(GLOBAL_FILE);

        for title in ["", "  \t\n "] {
            let error = add(&path, title).expect_err("empty titles should be rejected");
            assert!(error.to_string().contains("Todo title cannot be empty"));
        }
        assert!(!path.exists());
    }

    #[test]
    fn complete_persists_only_the_requested_todo() -> Result<()> {
        let dir = TestDir::new();
        let path = dir.path().join(GLOBAL_FILE);
        add(&path, "first task")?;
        add(&path, "second task")?;

        complete(&path, 2)?;
        complete(&path, 2)?;

        let store = load(&path)?;
        assert!(!store.todos[0].completed);
        assert!(store.todos[1].completed);
        Ok(())
    }

    #[test]
    fn complete_rejects_unknown_ids_without_changing_the_store() -> Result<()> {
        let dir = TestDir::new();
        let path = dir.path().join(GLOBAL_FILE);
        add(&path, "existing task")?;
        let before = fs::read_to_string(&path)?;

        let error = complete(&path, 42).expect_err("unknown IDs should be rejected");

        assert!(error.to_string().contains("Todo #42 does not exist"));
        assert_eq!(fs::read_to_string(&path)?, before);
        Ok(())
    }

    #[test]
    fn remove_deletes_only_the_requested_todo() -> Result<()> {
        let dir = TestDir::new();
        let path = dir.path().join(GLOBAL_FILE);
        add(&path, "first task")?;
        add(&path, "second task")?;

        remove(&path, 1)?;

        let store = load(&path)?;
        assert_eq!(store.todos.len(), 1);
        assert_eq!(store.todos[0].id, 2);
        assert_eq!(store.todos[0].title, "second task");
        Ok(())
    }

    #[test]
    fn remove_rejects_unknown_ids_without_changing_the_store() -> Result<()> {
        let dir = TestDir::new();
        let path = dir.path().join(GLOBAL_FILE);
        add(&path, "existing task")?;
        let before = fs::read_to_string(&path)?;

        let error = remove(&path, 42).expect_err("unknown IDs should be rejected");

        assert!(error.to_string().contains("Todo #42 does not exist"));
        assert_eq!(fs::read_to_string(&path)?, before);
        Ok(())
    }

    #[test]
    fn load_reports_malformed_toml_with_the_file_path() -> Result<()> {
        let dir = TestDir::new();
        let path = dir.path().join(GLOBAL_FILE);
        fs::write(&path, "todos = [\n")?;

        let error = load(&path).expect_err("malformed TOML should be rejected");

        assert!(error.to_string().contains("Invalid todo file"));
        assert!(format!("{error:#}").contains(&path.display().to_string()));
        Ok(())
    }

    #[test]
    fn load_reports_read_errors_with_the_file_path() -> Result<()> {
        let dir = TestDir::new();

        let error = load(dir.path()).expect_err("a directory cannot be read as a todo file");

        assert!(error.to_string().contains("Failed to read"));
        assert!(format!("{error:#}").contains(&dir.path().display().to_string()));
        Ok(())
    }

    #[test]
    fn project_operations_use_the_project_todo_file() -> Result<()> {
        let dir = TestDir::new();
        let project_a = dir.path().join("project-a");
        let project_b = dir.path().join("project-b");
        let todo_dir = dir.path().join(".dosa/todos");
        fs::create_dir_all(&project_a)?;
        fs::create_dir_all(&project_b)?;
        let project_a_todo = project_todo_path(&todo_dir, "project-a")?;
        let project_b_todo = project_todo_path(&todo_dir, "project-b")?;

        add_project(&project_a_todo, "project task")?;
        list_project(&project_a_todo)?;
        complete_project(&project_a_todo, 1)?;
        remove_project(&project_a_todo, 1)?;

        assert!(project_a_todo.is_file());
        assert!(load(&project_a_todo)?.todos.is_empty());
        assert_eq!(project_b_todo.file_name().unwrap(), "project-b_todo.toml");
        assert!(load(&project_b_todo)?.todos.is_empty());
        Ok(())
    }
}
