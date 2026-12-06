<h1 align="center">Dosa</h1>

<p align="center"><strong>A small-town project manager for your command line.</strong></p>

<p align="center">
  <a href="https://github.com/Mohammed-Saajid/Dosa/actions/workflows/ci.yml">
    <img src="https://github.com/Mohammed-Saajid/Dosa/actions/workflows/ci.yml/badge.svg" alt="CI" />
  </a>
</p>

<p align="center">
  <img src="assets/small_town.jpg" alt="A small town street" />
</p>

Dosa helps you discover, create, and open projects, while keeping global and per-project todos close at hand.

## Demo

<p align="center">
  <img src="assets/dosa_demo.gif" alt="Dosa command-line demo" width="800" />
</p>

## Features

- Discover projects in a configured directory and find them with fuzzy search.
- Open projects in VS Code, NeoVim, or Zed [and more to be added].
- Create and delete project directories from the command line.
- Keep global and per-project todo lists.
- Synchronize project directories with the saved project list and initialize todo files automatically.

## Requirements

- Rust 1.85 or later.
- Any one of the Supported Code Editors

## Installation

Install the published crate:

```bash
cargo install dosa
```

Or build from source:

```bash
git clone https://github.com/Mohammed-Saajid/Dosa.git
cd Dosa
cargo build --release
```

The binary is created at `target/release/dosa`.

## First Run and Configuration

Run `dosa` to create the configuration on first use. Dosa prompts for a code editor and projects directory. The configuration is saved at `~/.dosa/dosaconfig.toml`; the projects directory is relative to your home directory.

Example configuration:

```toml
code_editor = "code"
projects_dir = "Projects"
projects = []
```

Supported `code_editor` values are `code`, `nvim`, and `zed`. The `projects` list is maintained automatically.

## Usage

Open the fuzzy project picker:

```bash
dosa
```

Create or delete a project:

```bash
dosa new my-project
dosa delete my-project
```

Manage global todos:

```bash
dosa todo add "Review pull request"
dosa todo list
dosa todo complete 1
dosa todo remove 1
```

Manage a project's todos:

```bash
dosa project my-project add "Update dependencies"
dosa project my-project list
dosa project my-project complete 1
dosa project my-project remove 1
```

## Data and Project Synchronization

- Configuration: `~/.dosa/dosaconfig.toml`
- Global todos: `~/.dosa/todos/todo.toml`
- Project todos: `~/.dosa/todos/<project-name>_todo.toml`

On startup, Dosa synchronizes the configured project list with directories in the projects directory. New projects get an empty todo file unless one already exists. When a project has been removed, Dosa asks whether to delete its todo file. Declining preserves the todos; if that project is restored later, its saved todos are reused.



## License

Apache-2.0.

## Contributing

Contributions are welcome. Open an issue or pull request to report a problem or propose a change.
