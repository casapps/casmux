# casmux

[![CI](https://github.com/casapps/casmux/actions/workflows/ci.yml/badge.svg)](https://github.com/casapps/casmux/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/casapps/casmux)](https://github.com/casapps/casmux/releases)
[![License](https://img.shields.io/badge/license-MIT%20source%20%7C%20GPL--3.0--or--later%20binaries-blue.svg)](LICENSE.md)
[![Docs](https://readthedocs.org/projects/casapps-casmux/badge/?version=latest)](https://casapps-casmux.readthedocs.io/)

## About

casmux is an unreleased Rust terminal multiplexer project. The current build
provides named per-user PTY instances over local sockets, persisted instance
metadata, CLI/TUI/GUI socket, workspace and pane controls, and a per-user web
server. GUI terminal rendering and authenticated browser workflows remain
incomplete; see [TODO.AI.md](TODO.AI.md) for the implementation backlog.

## Features

- CLI commands for managing sockets, workspaces and panes
- A bounded local IPC protocol and per-user socket registry
- Per-user configuration and data paths
- CLI completion generation for Bash, Zsh, Fish and PowerShell
- TUI and GUI controls for sockets, workspaces and panes
- A per-user HTTP server with an implemented public page subset
- Embedded server templates and assets; authenticated instance switching and
  browser terminal behavior remain incomplete

See the [documentation](docs/index.md) for the current behavior and limitations.

## Installation

casmux has no published release or installer yet. Build it from a checkout with
the Docker-based workflow in [Development](#development). The build output is
placed under the project-scoped temporary directory described by the Makefile.

## Usage

The available subcommands include `list`, `new`, `workspace`, `pane`, `rename`,
`kill`, `config-path`, `default-config`, `about`, `licenses`, `batch` and
`repo`. `new` launches a named PTY-backed
instance running the selected command (or the current shell); `batch` starts
one pane per immediate child directory in a workspace; `repo` opens the current
repository using its push destination owner and name; `list` shows
registry status and `kill` closes a named instance after confirmation. The
default invocation accepts `--socket`, `--workspace`,
`--pane`, and `--dir`, followed by an optional command. It selects an existing
workspace or pane without changing its command or directory, or creates a
missing target using the supplied command and directory. The socket defaults
to `Default`; the directory defaults to the current directory and the command
defaults to `$SHELL` (or `sh` when unset). With no target flags, casmux selects
a native interface or headless server mode according to its display and
terminal environment. `casmux --server user` starts the current per-user HTTP
server; authenticated terminal workflows are still incomplete. Run
`casmux --help` for the generated argument reference.

```text
casmux list
casmux new NAME [--cwd DIRECTORY]
casmux [--socket NAME] batch WORKSPACE PARENT_DIRECTORY -- COMMAND ...
casmux [--socket NAME] repo
casmux rename OLD_NAME NEW_NAME
casmux kill NAME [--yes]
casmux workspace list|create|select|rename|close
casmux pane list|create|select|rename|close
casmux config-path
casmux default-config
casmux about
casmux licenses
casmux --socket work --workspace review --pane shell --dir /work/project -- bash
casmux --shell completions [bash|zsh|fish|powershell]
casmux --shell init [bash|zsh|fish|powershell]
```

Instance names must contain 1–64 bytes and use letters, digits, `.`, `_` or `-`.
The `new` command starts the command immediately and records the selected
working directory in per-user instance state. `batch` ignores files and
selects existing workspace and pane names without replacing their command or
working directory.

## GUI/TUI/CLI mode behavior

The default interface mode is `auto`. Interactive use selects the configured
GUI or TUI mode and otherwise chooses based on display and terminal
availability. Headless use starts the current per-user server listener. GUI
terminal rendering and authenticated browser terminal workflows remain
incomplete. Linux and BSD GUI work must support
both X11 and Wayland; neither backend is documented as production-ready yet.

## Configuration

The app reads `cli.yml` from the per-user configuration directory and can also
read a system configuration file. The user file is created from the embedded
defaults when absent. Current settings cover `display.mode`, TUI appearance,
CLI output formatting and paging, language selection, and
`multiplexer.restore_sessions`. The `debug` and `log` settings are present in
the template but do not all have runtime consumers yet. See [Configuration](docs/configuration.md) for
path, precedence and setting details.

## Development

All Rust tooling runs in the Docker toolchain through the repository Makefile;
there is no supported host-Cargo workflow. From the repository root:

```bash
make build
```

See the [development guide](docs/development.md) and [Docker notes](docker/README.md)
for the toolchain and output locations.

## Testing

The test target runs formatting, Clippy, dependency checks, coverage tests, Rust API docs, and
binary checks in the configured Docker toolchain:

```bash
make test
```

GUI backend verification requires separate X11 and Wayland display forwarding.
The current GUI scaffold has not completed those checks.

## License

Source is MIT licensed and distributed binaries are intended to use
GPL-3.0-or-later. See [LICENSE.md](LICENSE.md) for the license text and bundled
asset notices.
