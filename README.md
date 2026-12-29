# casmux

[![CI](https://github.com/casapps/casmux/actions/workflows/ci.yml/badge.svg)](https://github.com/casapps/casmux/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/casapps/casmux)](https://github.com/casapps/casmux/releases)
[![License](https://img.shields.io/badge/license-MIT%20source%20%7C%20GPL--3.0--or--later%20binaries-blue.svg)](LICENSE.md)
[![Docs](https://readthedocs.org/projects/casapps-casmux/badge/?version=latest)](https://casapps-casmux.readthedocs.io)

## About

casmux is a terminal multiplexer for persistent user-level instances,
workspaces, panes, and coding-agent workflows. Its single executable provides
CLI, TUI, and GUI surfaces, plus an authenticated web interface for managing
instances and using their terminals.

## Features

- Manage named local instances, workspaces, and panes.
- Clone an instance, workspace, or pane layout. A clone starts fresh login
  shells in saved working directories; it does not replay running commands,
  SSH sessions, agents, output, or process state.
- Use a workspace-rooted file tree in the TUI and GUI. File access stays within
  the persisted workspace root; symlinks are not followed.
- Use browser terminal and control surfaces, documented REST, OpenAPI,
  GraphQL, and MCP interfaces, and shell completions.
- Select bundled Nerd Font families for app-rendered terminal content. See
  [font assets and licenses](docs/fonts.md).

## Installation

Build debug binaries and the supported target set with `make build`, or build
production artifacts locally with `make release`. Both use the repository's
Docker Rust toolchain. See the [installation guide](docs/installation.md) for
container and service setup.

## Usage

Run `casmux --help` for the complete command reference. Common commands:

```text
casmux list
casmux new NAME
casmux clone SOURCE NEW_NAME
casmux workspace list
casmux workspace clone SOURCE NEW_NAME
casmux pane list
casmux pane clone SOURCE NEW_NAME
casmux rename OLD_NAME NEW_NAME
casmux kill NAME
```

## CLI, TUI, GUI, and server modes

One `casmux` executable selects its local surface automatically or through the
`display.mode` setting (`auto`, `gui`, or `tui`). The GUI supports both X11
(`DISPLAY`) and Wayland (`WAYLAND_DISPLAY`) sessions on Linux and BSD. Docker
forwarding examples for both backends are in the
[development guide](docs/development.md). The user server is started with
`casmux --server user`; system service management is also available. The
authenticated browser interface provides responsive instance, workspace,
pane, and terminal controls.

## Configuration

Client and server settings are documented separately in the
[configuration guide](docs/configuration.md). Use `casmux default-config` to
print the client defaults and `casmux config-path` to locate the client
configuration directory.

The CLI, TUI, GUI, and server support six locales: English (`en`), Spanish
(`es`), French (`fr`), German (`de`), Italian (`it`), and Arabic (`ar`). See
the [translation guide](docs/translating.md) for the locale workflow.

## Development

Install Docker and Make, then use the provided targets. Rust tooling runs in
the Docker toolchain; do not invoke Cargo directly on the host.

```bash
make build
make release
make docker
```

See the [development guide](docs/development.md) for the container workflows,
GUI forwarding, and documentation workflow.

## Testing

Run the Docker-based test and quality gates with:

```bash
make test
```

For GUI changes, use the X11 and Wayland forwarding examples in the
[development guide](docs/development.md) to exercise both display backends.

## License

Source code is MIT licensed. Built binaries are GPL-3.0-or-later. Bundled
fonts and other third-party assets retain their upstream licenses and notices;
see [LICENSE.md](LICENSE.md) and [font provenance](docs/fonts.md).
