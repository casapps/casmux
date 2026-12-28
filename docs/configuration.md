# Configuration

Client configuration controls interface selection, TUI behavior, GUI font
preferences, output, session recovery, key bindings, and language. Server
configuration is separate and never shares the client's files or data paths.

## Files

The user file is `cli.yml` under the platform's per-user configuration path.
The app creates it with embedded defaults when it does not exist. The optional
global file is read-only; casmux never creates or writes it.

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
recovery state stays under the same per-user data root.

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
| `tui.enabled` | boolean | `true` | Allows TUI mode. |
| `tui.mouse` | boolean | `true` | Enables TUI mouse input. |
| `tui.unicode` | boolean | `true` | Uses Unicode box-drawing and symbols; `false` selects ASCII. |
| `tui.theme` | string | `dark` | Selects `dark`, `light` or `system` TUI colors. |
| `gui.font_family` | string | `sauce_code_pro` | Selects `sauce_code_pro`, `space_mono`, `ubuntu_mono`, `noto_sans_mono` or `symbols_only` for GUI text and app-rendered terminal content. |
| `gui.font_size` | integer | `14` | GUI font size in points, from 8 through 32. The TUI uses the external terminal's font. |
| `output.format` | string | `table` | Selects `table` (`NAME`, `STATUS`, `TITLE` columns), `plain` or `json` output for `casmux list`; `--format` and `CASMUX_OUTPUT_FORMAT` override the file. |
| `output.color` | string or boolean | `auto` | Controls ANSI output on a TTY. `--color`, `CASMUX_OUTPUT_COLOR`, `NO_COLOR` and `TERM=dumb` follow the documented output precedence. |
| `output.emoji` | boolean | automatic | Controls supported CLI success icons on a TTY; `CASMUX_OUTPUT_EMOJI` overrides the file, while non-empty `NO_COLOR` disables icons. |
| `output.pager` | string | `auto` | Accepts `auto`, `always` or `never`. Automatic paging is limited to long non-JSON output on a suitable terminal. |
| `output.quiet` | boolean | `false` | Suppresses non-essential success messages; data output such as `list` remains visible. |
| `output.verbose` | boolean | `false` | Adds the instance count, resolved local registry scope, request ID and elapsed time to non-JSON `list` output; configured by file/environment only, with no `--verbose` flag. |
| `multiplexer.restore_sessions` | string or boolean | `always` | `always` restores saved state, `ask` prompts before restore, and `none` or a falsey value starts fresh. |
| `multiplexer.prefix` | string | `Ctrl+B` | Prefix used for one-shot manager actions while attached to a terminal. |
| `multiplexer.bindings` | mapping | See defaults below | Maps action IDs to final keys after the prefix; manager-list actions remain direct. |
| `defaults.lang` | string | `auto` | Selects CLI, TUI and GUI language. `auto` uses `LC_ALL`, then `LANG`, then English; `--lang` overrides this value. Supported locales are English, Spanish, French, German, Italian and Arabic. |

Default bindings are `help.toggle=?`, `app.quit=q`, `socket.filter=/`,
`socket.attach=Enter`, `socket.create=n`, `socket.close=d`,
`workspace.previous=[`, `workspace.next=]`, `workspace.create=w`,
`workspace.rename=r`, `workspace.close=X`, `pane.previous=,`, `pane.next=.`,
`pane.create=p`, `pane.rename=R`, `pane.split_horizontal=s`,
`pane.split_vertical=S`, `pane.reorder_up=<`, `pane.reorder_down=>`,
`pane.move=m`, `workspace.layout_reset=L`, `workspace.sync_toggle=y`,
`pane.close=x`, `list.up=k`, `list.down=j`, `list.first=g`, `list.last=G`,
`preset.manager=P`, `terminal.detach=Ctrl+]`,
`terminal.pane_previous=Ctrl+Left`, `terminal.pane_next=Ctrl+Right`,
`terminal.resize_left=Ctrl+Alt+Left`, `terminal.resize_right=Ctrl+Alt+Right`,
`terminal.resize_up=Ctrl+Alt+Up`, `terminal.resize_down=Ctrl+Alt+Down`,
`notification.history=F2`, `terminal.zoom=F3`,
`clipboard.copy=Ctrl+Shift+C`, and `clipboard.paste=Ctrl+Shift+V`.

An invalid setting in the user file falls through to its global-file value,
then to the built-in default, with one warning naming the key and file. Empty
or invalid prefix values therefore use `Ctrl+B` only when no lower layer has
a usable value; malformed binding entries are discarded individually.
`casmux default-config` prints the exact embedded template.

## Environment variables

`CASMUX_OUTPUT_FORMAT`, `CASMUX_OUTPUT_COLOR` and `CASMUX_OUTPUT_EMOJI`
override the matching settings in `cli.yml`. `LC_ALL` and `LANG` select the
language when `defaults.lang` is `auto`; `--lang` has the highest priority. A
non-empty `NO_COLOR` disables color and emoji output. `PAGER` selects the pager command; it is split on
spaces and launched without a shell. The selected shell for completion
generation is inferred from `$SHELL` when `--shell` omits an explicit shell
name.
