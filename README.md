# casmux

[![Release](https://img.shields.io/github/v/release/casapps/casmux)](https://github.com/casapps/casmux/releases)
[![License](https://img.shields.io/badge/license-MIT%20source%20%7C%20GPL--3.0--or--later%20binaries-blue.svg)](LICENSE.md)
[![Docs](https://img.shields.io/badge/docs-repository-blue)](https://github.com/casapps/casmux/tree/main/docs)

## About

casmux is an unreleased Rust terminal multiplexer project. Its intended product
combines persistent user-level sockets, workspaces and panes with GUI, TUI,
CLI and browser surfaces. The current application is still an early scaffold;
the complete terminal-session and server workflows described in [IDEA.md](IDEA.md)
are not implemented yet.

## Features

- CLI commands for listing, creating, renaming and removing saved session
  metadata
- Per-user configuration and data paths
- CLI completion generation for Bash, Zsh, Fish and PowerShell
- GUI, TUI and server code scaffolding; these surfaces are not yet complete

See the [documentation](docs/index.md) for the current behavior and limitations.

## Installation

casmux has no published release or installer yet. Build it from a checkout with
the Docker-based workflow in [Development](#development). The build output is
placed under the project-scoped temporary directory described by the Makefile.

## Usage

The available subcommands are `list`, `new`, `rename`, `kill`, `config-path`,
`default-config`, `about` and `licenses`. `new` stores session metadata and
does not launch a shell or terminal process. With no subcommand, casmux shows
its current CLI scaffold. Run `casmux --help` in the toolchain container for
the generated argument reference.

```text
casmux list
casmux new NAME [--cwd DIRECTORY]
casmux rename OLD_NAME NEW_NAME
casmux kill NAME
casmux config-path
casmux default-config
casmux about
casmux licenses
casmux --shell completions [bash|zsh|fish|powershell]
casmux --shell init [bash|zsh|fish|powershell]
```

Session names must contain 1–64 bytes and use letters, digits, `.`, `_` or `-`.
The `new` command records the selected working directory and a shell command in
the session snapshot; it does not execute that command.

## GUI/TUI/CLI mode behavior

The default interface mode is `auto`. The current mode detector selects the
configured GUI or TUI mode, but the default `auto` path uses the CLI scaffold.
The GUI and TUI surfaces are incomplete. Linux and BSD GUI work must support
both X11 and Wayland; neither backend is documented as production-ready yet.

## Configuration

The app reads `cli.yml` from the per-user configuration directory and can also
read a system configuration file. The user file is created from the embedded
defaults when absent. Current settings cover `display.mode` and basic TUI
appearance (`enabled`, `mouse`, `unicode` and `theme`). The embedded template
also includes output and logging defaults that are not all wired into runtime
behavior. See [Configuration](docs/configuration.md) for path and setting
details.

## Development

All Rust tooling runs in the Docker toolchain through the repository Makefile;
there is no supported host-Cargo workflow. From the repository root:

```bash
make build
```

See the [development guide](docs/development.md) and [Docker notes](docker/README.md)
for the toolchain and output locations.

## Testing

The test target runs formatting, Clippy, dependency checks, coverage tests, and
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
