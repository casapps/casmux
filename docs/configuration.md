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

Named instance discovery records are stored in the per-user socket directory
as `registry.json`. The registry stores ownership and liveness metadata; each
instance's local socket carries terminal traffic. The separate runtime and
recovery store types are not yet wired into instance startup.

| Platform | Data directory |
|---|---|
| Linux and other Unix-like systems | `$HOME/.local/share/casapps/casmux/` |
| macOS | `$HOME/Library/Application Support/casapps/casmux/` |
| Windows | `%LOCALAPPDATA%\casapps\casmux\` |

The socket directory is `sockets/` below the Linux and Windows data paths and
the application support directory on macOS. The registry file is
`{socket_directory}/registry.json`.

## Server mode

`casmux --server user` reads a separate server configuration directory. It
loads `server.yml`, then non-hidden YAML files in `server.d/` in filename
order, then `secrets.yml`. Server files with secrets must remain private.

| Platform | Config | Data | Cache | Log |
|---|---|---|---|---|
| Linux and BSD | `$HOME/.config/casapps/casmux/server/` | `$HOME/.local/share/casapps/casmux/server/` | `$HOME/.cache/casapps/casmux/server/` | `$HOME/.local/log/casapps/casmux/server/` |
| macOS | `$HOME/Library/Application Support/casapps/casmux/server/` | `$HOME/Library/Application Support/casapps/casmux/server/` | `$HOME/Library/Caches/casapps/casmux/server/` | `$HOME/Library/Logs/casapps/casmux/server/` |
| Windows | `%APPDATA%\casapps\casmux\server\` | `%LOCALAPPDATA%\casapps\casmux\server\` | `%LOCALAPPDATA%\casapps\casmux\server\cache\` | `%LOCALAPPDATA%\casapps\casmux\server\logs\` |

`--config`, `--data`, `--cache` and `--log` override those directories. The
server creates the directories with private permissions.

`server.port` and `server.address` can be set in `server.yml`, with `PORT` and
`LISTEN` environment variables or `--port` and `--address` command-line flags
taking higher precedence. The default address is `127.0.0.1`; the default port
is a selected high port, or port 80 inside an application container. The
server also accepts the `CONFIG_DIR`, `DATA_DIR`, `CACHE_DIR`, `LOG_DIR` and
`DATABASE_DIR` directory environment variables.

`healthz.root.enabled` defaults to `false`; set it to `true` in `server.yml` to
mount `/healthz` as an alias of `/server/healthz`.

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
| `output.format` | string | `table` | Selects `table` (`NAME`, `STATUS`, `TITLE` columns), `plain` or `json` output for `casmux list`; `--format` and `CASMUX_OUTPUT_FORMAT` override the file. |
| `output.color` | string or boolean | `auto` | Controls ANSI output on a TTY. `--color`, `CASMUX_OUTPUT_COLOR`, `NO_COLOR` and `TERM=dumb` follow the documented output precedence. |
| `output.emoji` | boolean | automatic | Controls supported CLI success icons on a TTY; `CASMUX_OUTPUT_EMOJI` overrides the file, while non-empty `NO_COLOR` disables icons. |
| `output.pager` | string | `auto` | Accepts `auto`, `always` or `never`. Automatic paging is limited to long non-JSON output on a suitable terminal. |
| `output.quiet` | boolean | `false` | Suppresses non-essential success messages; data output such as `list` remains visible. |
| `output.verbose` | boolean | `false` | Adds the instance count, resolved local registry scope, request ID and elapsed time to non-JSON `list` output; configured by file/environment only, with no `--verbose` flag. |
| `multiplexer.restore_sessions` | string or boolean | `always` | `always` restores saved state, `ask` prompts once per instance currently started, and `none` or a falsey value starts fresh. One all-or-none decision across all registered sockets is not implemented yet. |
| `debug` | boolean | `false` | Embedded template value; not currently connected to runtime behavior. |
| `defaults.lang` | string | `auto` | Selects CLI, TUI and GUI language. `auto` uses `LC_ALL`, then `LANG`, then English; `--lang` overrides this value. Supported locales are English, Spanish, French, German, Italian and Arabic. |
| `log.level` | string | `warn` | Embedded template value; not currently connected to runtime behavior. |
| `log.file` | string | empty | Embedded template value; not currently connected to runtime behavior. |
| `log.rotate` | string | `weekly,50MB` | Embedded template value; not currently connected to runtime behavior. |
| `log.keep` | string | `none` | Embedded template value; not currently connected to runtime behavior. |
| `log.compress` | boolean | `false` | Embedded template value; not currently connected to runtime behavior. |

The embedded template also contains `debug` and `log` settings whose runtime
consumers are not yet implemented. `casmux default-config` prints the exact
embedded template.

## Environment variables

`CASMUX_OUTPUT_FORMAT`, `CASMUX_OUTPUT_COLOR` and `CASMUX_OUTPUT_EMOJI`
override the matching settings in `cli.yml`. `LC_ALL` and `LANG` select the
language when `defaults.lang` is `auto`; `--lang` has the highest priority. A
non-empty `NO_COLOR` disables
color and emoji output. `PAGER` selects the pager command; it is split on
spaces and launched without a shell. The selected shell for completion
generation is inferred from `$SHELL` when `--shell` omits an explicit shell
name.
