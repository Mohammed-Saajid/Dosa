# Config

This file is created to explain the structure and purpose of the Config of the dosa project.

## Structure
The current implementation is a `.dosa` folder in root dir consisting of multiple files.

### dosaconfig.toml
This includes:
- the default code editor
- the projects directory
- the names of projects previously synchronized

### todo dir
Located at `~/.dosa/todos`, this includes:
- The global todo file `todo.toml`
- A separate `<project-name>_todo.toml` file for each project

## Logic Involved
1. The config file is loaded into the memory [x]
2. If there is no config file, new config file is written into the place  [x]
3. On startup, the project names in `dosaconfig.toml` are synchronized with the directories in the configured projects directory. [x]
4. When a project has been deleted, the user is asked whether to delete its todo file. Declining keeps its todos; restoring the project reuses them. [x]
5. When a project is added, an empty todo file is created automatically unless a saved todo file already exists. [x]

## Future Work
Planning to implement project templates [different project directory structures of different stacks]