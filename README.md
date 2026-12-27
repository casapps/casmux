# casmux

[![CI](https://github.com/casapps/casmux/actions/workflows/ci.yml/badge.svg)](https://github.com/casapps/casmux/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/casapps/casmux)](https://github.com/casapps/casmux/releases)
[![License](https://img.shields.io/github/license/casapps/casmux)](LICENSE.md)

## About

casmux is an early-stage Rust terminal multiplexer project for persistent
sessions, built-in multiplexer conveniences, and local coding-agent workflows.
The intended product combines session, window, and pane management with
GUI, TUI, and CLI surfaces.

> **Status:** casmux is not released. The current implementation is an initial
> application scaffold; session persistence exists, while terminal process
> management, client/server IPC, and the full multiplexer feature set remain
> unfinished. See `TODO.AI.md` for the implementation backlog.

## Features

- Initial Rust application scaffold with GUI, TUI, and CLI entry points
- Per-user configuration and session metadata storage
- Built-in shell completion generation and initialization commands
- Docker based development, test, and runtime image scaffolding

See `IDEA.md` for the full feature and design specification.

## Build the scaffold

There is no release or installer yet. Build the current scaffold from the
repository root with the Docker-based development workflow below.

## Usage

The current command set is limited to `list`, `new`, `rename`, `kill`,
`config-path`, `default-config`, `about`, and `licenses`. `new` records session
metadata; it does not yet launch a terminal process. Run `casmux --help` for
the available command and flag reference after building the application.

## GUI/TUI/CLI mode behavior

Mode is auto-detected at launch. Set `display.mode` in `cli.yml` to `auto`,
`gui` or `tui` to choose the default native interface; command invocations use
the CLI.

The scaffold includes GUI dependencies configured for X11 and Wayland. The
complete desktop interaction model and backend smoke tests are unfinished.

## Configuration

casmux works with its built-in defaults. On first launch it creates the
per-user `cli.yml` with its defaults commented out. Set `display.mode` to
`auto`, `gui` or `tui` to choose the default native interface. Display and TUI
settings resolve from built-in defaults, the optional read-only system file,
then the user's file. On Linux, the system file is
`/etc/casapps/cli/casmux.yml`; the embedded user-file template is in
`assets/default-cli.yml`.

## Development

All builds and tooling run inside Docker — there is no supported host-cargo
workflow.

```bash
make build
make test
make lint
```

See `docker/README.md` for image details and `AI.md` → PART 5 for the toolchain
and packaging requirements.

## License

MIT — see [LICENSE.md](LICENSE.md) for the full license text and third-party
attributions.

## Author

🤖 casjay: [GitHub](https://github.com/casjay) 🤖
