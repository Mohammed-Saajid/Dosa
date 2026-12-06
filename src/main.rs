use anyhow::{Context, Result};
use clap::Parser;
mod cli;
mod core;
mod editors;
mod projects;
use crate::cli::main_struct::{Cli, Commands};
use crate::core::{config::Config, todos::handle_todo};
use crate::projects::{
    create_project_dir, delete_project, project_picker, synchronize_project_todos,
};

fn main() -> Result<()> {
    let args = Cli::parse();
    let mut config = Config::load_config()?;
    let home_dir = dirs::home_dir().context("Unable to find home directory")?;
    let projects_dir = home_dir.join(&config.projects_dir);
    let todo_dir = home_dir.join(Config::DOSA_TODO_REL_DIR);
    let config_path = home_dir.join(Config::DOSA_CONFIG_REL_PATH);

    synchronize_project_todos(&projects_dir, &todo_dir, &config_path, &mut config)?;

    match args.command {
        Some(Commands::New { name }) => {
            create_project_dir(&projects_dir, &name)?;
            synchronize_project_todos(&projects_dir, &todo_dir, &config_path, &mut config)?;
        }
        Some(Commands::Delete { name }) => {
            delete_project(&projects_dir, &name)?;
            synchronize_project_todos(&projects_dir, &todo_dir, &config_path, &mut config)?;
        }
        Some(Commands::Todo { command }) => handle_todo(command, None, &projects_dir)?,
        Some(Commands::Project { name, command }) => {
            handle_todo(command, Some(name), &projects_dir)?
        }
        None => {
            project_picker(&projects_dir, &config)?;
        }
    }

    Ok(())
}
