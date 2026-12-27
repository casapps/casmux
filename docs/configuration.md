# Configuration

Configuration is loaded from a user file and an optional system file. The
current runtime uses `display` and `tui` settings; additional keys in the
embedded template are not all connected to runtime behavior.

## Files

The user file is `cli.yml` under the platform's per-user configuration path.
The app creates it with embedded defaults when it does not exist.

| Platform | User configuration directory |
|---|---|
| Linux and other Unix-like systems | `$HOME/.config/casapps/casmux/` |
| macOS | `$HOME/Library/Application Support/casapps/casmux/` |
| Windows | `%APPDATA%\casapps\casmux\` |

The optional read-only system file is `/etc/casapps/cli/casmux.yml` on Linux,
`/usr/local/etc/casapps/cli/casmux.yml` on FreeBSD, NetBSD and OpenBSD,
`/Library/Application Support/casapps/cli/casmux.yml` on macOS, and
`%ProgramData%\casapps\cli\casmux.yml` on Windows.

Session metadata is stored separately under the per-user data directory in
`sessions.json`:

| Platform | Data directory |
|---|---|
| Linux and other Unix-like systems | `$HOME/.local/share/casapps/casmux/` |
| macOS | `$HOME/Library/Application Support/casapps/casmux/` |
| Windows | `%LOCALAPPDATA%\casapps\casmux\` |

## Precedence

The system file is loaded first; keys in the user `cli.yml` override matching
system values. Missing keys use built-in defaults. A malformed file is ignored
with a warning; an unreadable user file returns an error.

## Settings

| Key | Type | Default | Current effect |
|---|---|---|---|
| `display.mode` | string | `auto` | Selects automatic, GUI or TUI mode. Accepted values are `auto`, `gui` and `tui`. |
| `tui.enabled` | boolean | `true` | TUI setting; the current TUI surface is incomplete. |
| `tui.mouse` | boolean | `true` | TUI setting; the current TUI surface is incomplete. |
| `tui.unicode` | boolean | `true` | TUI setting; the current TUI surface is incomplete. |
| `tui.theme` | string | `dark` | TUI appearance setting; the current TUI surface is incomplete. |
| `output.format` | string | `table` | Embedded template value; not currently connected to runtime behavior. |
| `output.color` | string | `auto` | Embedded template value; not currently connected to runtime behavior. |
| `output.pager` | string | `auto` | Embedded template value; not currently connected to runtime behavior. |
| `output.quiet` | boolean | `false` | Embedded template value; not currently connected to runtime behavior. |
| `output.verbose` | boolean | `false` | Embedded template value; not currently connected to runtime behavior. |
| `debug` | boolean | `false` | Embedded template value; not currently connected to runtime behavior. |
| `defaults.lang` | string | `auto` | Embedded template value; not currently connected to runtime behavior. |
| `log.level` | string | `warn` | Embedded template value; not currently connected to runtime behavior. |
| `log.file` | string | empty | Embedded template value; not currently connected to runtime behavior. |
| `log.rotate` | string | `weekly,50MB` | Embedded template value; not currently connected to runtime behavior. |
| `log.keep` | string | `none` | Embedded template value; not currently connected to runtime behavior. |
| `log.compress` | boolean | `false` | Embedded template value; not currently connected to runtime behavior. |

The embedded config template also contains `output`, `debug`, `defaults` and
`log` keys. They are currently template content and do not all affect runtime
behavior. `casmux default-config` prints the exact embedded template.

## Environment variables

The current configuration loader does not define environment-variable
overrides. The selected shell for completion generation is inferred from
`$SHELL` when `--shell` omits an explicit shell name.
