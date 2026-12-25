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

## Installation

```bash
# universal install script (curl/wget, OS+arch detection, sudo-aware)
curl -fsSL https://raw.githubusercontent.com/casapps/casmux/main/install.sh | sh

# Homebrew (macOS/Linux)
brew install casapps/casmux/casmux

# Debian/Ubuntu
curl -fsSL https://github.com/casapps/casmux/releases/latest/download/casmux.deb -o casmux.deb
sudo dpkg -i casmux.deb
```

Or download a prebuilt binary for your platform from the
[releases page](https://github.com/casapps/casmux/releases) — every release
ships linux/darwin/windows/freebsd/netbsd/openbsd across amd64/arm64.

## Usage

The current command set is limited to `list`, `new`, `rename`, `kill`,
`config-path`, `default-config`, `about`, and `licenses`. `new` records session
metadata; it does not yet launch a terminal process. Run `casmux --help` for
the available command and flag reference after building the application.

## GUI/TUI/CLI mode behavior

Mode is auto-detected at launch, with `--ui gui|tui|cli` as an explicit
override. The current detection selects GUI when a display is available, TUI
for a suitable terminal, and CLI otherwise.

The GUI surface treats **X11 and Wayland as equally first-class backends** —
neither is a fallback for the other. Display scale factor (HiDPI) is read
from the OS automatically. A single OS-level window is the default, with
sessions/windows navigated inside it; an individual session or window can be
popped out into its own window on request.

## Configuration

casmux works with its built-in defaults. The current configuration supports
selecting the default UI mode in the per-user `config.toml`; see
`assets/default-config.toml`.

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
