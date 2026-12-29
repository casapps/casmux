# CLI reference

The CLI manages named per-user PTY instances and provides configuration, build
and license information. An instance starts a command in a PTY and exposes a
local socket protocol. The default invocation can attach to a socket and select
a workspace and pane.

## Commands

| Command | Behavior |
|---|---|
| `casmux list` | Lists registered instances, their liveness state and title, or prints the localized empty state. |
| `casmux new NAME [--dir DIRECTORY] [-- COMMAND ...]` | Launches a named PTY instance. Defaults `--dir` to the current directory and starts the current shell when no command is supplied. |
| `casmux [--socket NAME] batch WORKSPACE PARENT_DIRECTORY [-- COMMAND ...]` | Creates or selects one pane for each immediate child directory and starts the command in each new pane. |
| `casmux [--socket NAME] repo` | Attaches to the pane named after the current repository in a workspace named after its push destination owner or organization. |
| `casmux [--socket NAME] workspace list` | Lists workspaces and marks the active workspace. |
| `casmux [--socket NAME] workspace create NAME` | Creates and selects a workspace. |
| `casmux [--socket NAME] workspace clone SOURCE NEW_NAME` | Clones a workspace's layout, settings, root and panes into a uniquely named workspace. Every cloned pane starts a fresh login shell in its saved working directory. |
| `casmux [--socket NAME] workspace select NAME` | Selects an existing workspace. |
| `casmux [--socket NAME] workspace rename OLD_NAME NEW_NAME` | Renames a workspace. |
| `casmux [--socket NAME] workspace close NAME [--yes]` | Closes a workspace and its panes; noninteractive use requires `--yes`. |
| `casmux [--socket NAME] [--workspace WORKSPACE] pane list` | Lists panes in the selected workspace. |
| `casmux [--socket NAME] [--workspace WORKSPACE] pane create NAME [--dir DIRECTORY] [-- COMMAND ...]` | Creates a pane in the selected workspace. |
| `casmux [--socket NAME] [--workspace WORKSPACE] pane clone SOURCE NEW_NAME` | Clones one pane's settings and working directory, then starts a fresh login shell. |
| `casmux [--socket NAME] [--workspace WORKSPACE] pane select NAME` | Selects a pane in the selected workspace. |
| `casmux [--socket NAME] [--workspace WORKSPACE] pane rename OLD_NAME NEW_NAME` | Renames a pane. |
| `casmux [--socket NAME] [--workspace WORKSPACE] pane close NAME [--yes]` | Closes a pane and its process; noninteractive use requires `--yes`. |
| `casmux rename OLD_NAME NEW_NAME` | Renames a live instance owned by the current user; names are 1–64 ASCII letters, digits, dots, underscores or hyphens and must be unique without regard to case. |
| `casmux clone SOURCE NEW_NAME` | Clones a socket, including its workspaces, layouts, settings, roots and panes; each cloned pane starts a fresh login shell. |
| `casmux kill NAME [--yes]` | Closes the named instance and its child process; noninteractive use requires `--yes`. |
| `casmux config-path` | Prints the user configuration path. |
| `casmux default-config` | Prints the embedded configuration template. |
| `casmux about` | Prints version, commit, build epoch and the official site when configured. |
| `casmux licenses` | Prints the bundled license text. |

`-v` and `--version` print the executable name, build version, short commit,
UTC build timestamp, Rust toolchain version and target triple, then exit.

Instance, workspace and pane names must be 1–64 bytes and contain only ASCII
letters, digits, `.`, `_` or `-`.

## Socket, workspace and pane targets

The default invocation accepts `--socket NAME`, `--workspace NAME`,
`--pane NAME`, and `--dir DIRECTORY` before an optional command introduced by
`--`. The socket defaults to `Default`; the directory defaults to the caller’s
current directory; and the command defaults to `$SHELL` (or `sh` when unset).

Workspace and pane names are matched without regard to ASCII letter case. A
matching existing workspace or pane is selected, and the supplied directory
and command are ignored for that existing target. A missing workspace is
created. A missing pane is created in the selected workspace using the supplied
directory and command. Without `--workspace`, a pane target uses the active
workspace, or `main` when the socket has no active workspace.

```bash
casmux --socket work --workspace review --pane shell --dir /work/project -- bash
casmux --socket work --workspace review --pane shell
```

The second command selects the existing target if present. If the pane does not
exist, it starts the current shell in the current directory.

Clone targets must be unused and unique without regard to case. A socket clone
copies all workspaces; a workspace clone copies all panes; a pane clone copies
one pane. Clones preserve layout, synchronization settings, workspace roots,
and pane working directories. Each cloned pane starts a new login shell. A
clone operation either creates the complete clone or removes all state and
processes created by that operation if a pane cannot start or persistence
fails. The source remains unchanged. Running processes, terminal output, and
command history are not copied, and commands are never replayed.

```bash
casmux clone Default review
casmux workspace clone main review
casmux --workspace review pane clone shell editor
```

## Repository shortcut

`repo` resolves the current repository’s configured push remote and uses the
remote owner or organization as the workspace and repository name as the pane.
It checks the branch push remote, `remote.pushDefault`, the branch remote, and
then `origin`; Git’s push URL configuration is honored. The socket defaults to
`Default`. The command starts `$SHELL` (or `sh` when unset) in the current
directory only when the target pane does not already exist.

```bash
casmux --socket work repo
```

## Batch directories

`batch` examines only the immediate child directories of `PARENT_DIRECTORY`;
files are ignored. Each child directory name becomes a pane name in the chosen
workspace, and a new pane starts the command with that child as its working
directory. The socket defaults to `Default`. If a case-insensitive workspace
and pane match already exists, casmux selects it and leaves its command and
working directory unchanged. Child names that collide case-insensitively are
rejected before any instance is started. If the parent has no child
directories, the command succeeds without creating an instance.

```bash
casmux --socket work batch review /work/projects -- bash -l
```

## Interface mode

Without a subcommand, `display.mode` selects `auto`, `gui` or `tui`. Automatic
mode uses the display and terminal environment; headless mode starts the
per-user server listener. Explicitly start that listener with
`casmux --server user`. GUI and TUI provide socket, workspace and pane
management with terminal attachment. The GUI also provides terminal input,
scrollback, clipboard controls, and a workspace-rooted file tree. In the TUI,
`F4` opens the file tree; the GUI exposes it as a collapsible tree. Selecting a
file opens it with the first available `$VISUAL` or `$EDITOR`, then uses the
operating system's default handler if neither editor is available. File-tree
navigation remains inside the workspace root and does not follow symlinks. A
new local workspace starts at the caller's current directory; a server-created
workspace starts at the active pane's working directory or, without an active
pane, the user's home directory.
When the launched editor is a detected supported editor (`vi`, `vim`, `nvim`,
`view`, `helix`, or `hx`), the configured previous-pane and next-pane keys send
`Ctrl+W h` and `Ctrl+W l` to that editor. Other editors receive no editor
navigation sequences. Use `casmux --help` for current flags and generated
completions.

## Output

`--format table|plain|json` controls `casmux list`; the default is `table`.
`--lang CODE` selects a supported output language. It overrides `defaults.lang`
in `cli.yml`; when both are `auto`, casmux checks `LC_ALL`, then `LANG`, and
falls back to English. Supported locales are `en`, `es`, `fr`, `de`, `it` and
`ar`.
Table output has `NAME`, `STATUS`, and `TITLE` columns; plain output keeps one
space-separated instance per line.
`CASMUX_OUTPUT_FORMAT` overrides `output.format` from `cli.yml`, and the flag
has the highest precedence. Other data commands keep their documented text
format. `--color` accepts `auto`, a truthy value or a falsey value. Color and
emoji output require a TTY; a non-empty `NO_COLOR` disables both. `TERM=dumb`
disables them, except that `--color=on` may restore ANSI color on a TTY.

The `output.pager` setting accepts `auto`, `always` and `never`. Automatic
paging applies to table or plain output taller than the terminal when stdin
and stdout are terminals and `TERM` is not `dumb`. `PAGER` is split on spaces
and launched without a shell; casmux falls back to `less`, then `more`, and
prints directly if no pager can start. `output.quiet` suppresses non-essential
success messages but leaves data output visible. `output.verbose` adds detail
lines with the resolved server, JSON-RPC request ID and elapsed time to
non-JSON instance listings. It is configured in `cli.yml`; casmux has no
`--verbose` flag.

## Shell completions

The `--shell` option accepts `completions` or `init`, optionally followed by
`bash`, `zsh`, `fish` or `powershell`. Without a shell name, casmux uses the
basename of `$SHELL` and falls back to Bash.

```bash
casmux --shell completions bash
casmux --shell init zsh
```

`init` prints the shell command that loads generated completions; it does not
edit shell startup files.

## Server and service flags

Server operations default to the current user's server scope. `--server
system` selects the system service. `--mode` accepts `production`,
`development` or `debug`. The `--config`, `--data`, `--cache`, `--log` and
`--backup` flags select server directories; `--pid` selects the PID file,
`--address` and `--port` configure the listener, and `--baseurl` sets its URL
path prefix. `--daemon` detaches the server process and `--debug` enables debug
mode.

`--status` prints the current health document and exits `0` when healthy or
`1` when unhealthy. It reads the local running server state and does not check
for a release. `--service` accepts `start`, `stop`, `restart`, `reload`,
`--install`, `--disable`, `--uninstall` or `--help`; the help form reports the
installed service state. `--update` accepts `check`, `yes` or
`branch stable|beta|devel`; omitting an action runs `yes` and performs an
update. `--maintenance update` provides the same update actions.

## Maintenance commands

Run `casmux --maintenance --help` for the command list. Commands that change
operator or security state require the server operator token or root as
described in help; destructive actions also require typed confirmation unless
the command documents `--yes`.

| Command | Purpose |
|---|---|
| `casmux --maintenance backup [FILE] [--include-ssl] [--include-data]` | Creates a backup. Without `FILE`, writes a dated archive in the configured backup directory. `--include-ssl` and `--include-data` add those directories. |
| `casmux --maintenance backup test [FILE]` | Verifies an archive without changing live data. Without `FILE`, tests the newest full backup. |
| `casmux --maintenance restore [FILE]` | Restores the specified archive or, without a file, the newest full backup. |
| `casmux --maintenance update check|yes|branch stable|beta|devel` | Checks for, installs, or selects an update channel. |
| `casmux --maintenance mode production|development|debug` | Changes application mode. Debug mode is an explicit opt-in. |
| `casmux --maintenance setup` | Initializes first-run state or performs privileged admin recovery; it does not reset existing configuration. |
| `casmux --maintenance setup-token` | Rotates the pending setup token; requires root and an interactive terminal, and prints the new token once. |
| `casmux --maintenance pgp generate` | Generates a key pair and publishes its public key to configured keyservers. |
| `casmux --maintenance pgp rotate` | Rotates the key pair and re-encrypts stored reports. |
| `casmux --maintenance pgp publish` | Publishes the public key to configured keyservers. |
| `casmux --maintenance pgp export public [PATH]` | Prints or writes the public key. |
| `casmux --maintenance pgp export private PATH` | Exports the decrypted private key to a mode-0600 file after sensitive-operation confirmation. |
| `casmux --maintenance pgp import FILE` | Imports and encrypts an existing private key. |
| `casmux --maintenance pgp delete` | Deletes the key pair after typed confirmation. |
| `casmux --maintenance security list|show|export|update ...` | Lists or manages security reports; `list` and `show` print metadata, while `export` writes the encrypted message to a file. |
| `casmux --maintenance secret rotate installation_secret|encryption_key` | Rotates one of the two manually rotatable server secrets. Requires typed confirmation. |
| `casmux --maintenance token list` | Lists API token prefixes, scopes and owners. |
| `casmux --maintenance token revoke PREFIX` | Revokes a token; requires typed confirmation. |
| `casmux --maintenance scheduler list|show ID|history ID|run ID|enable ID|disable ID` | Inspects or controls scheduled tasks. Run, enable and disable actions are audited. |
| `casmux --maintenance config show` | Prints merged settings and their supplying layer; secret values are masked. |
| `casmux --maintenance data export|delete --user USERNAME|--owner OWNER` | Exports or deletes one user's or owner's server records. Deletion asks for the subject identifier unless `--yes` is supplied. |
| `casmux --maintenance compliance report` | Prints enabled standards, retention periods, aggregate counts and recent compliance events. |
| `casmux --maintenance email test [--to ADDRESS] [--dry-run]` | Sends a test message; `--dry-run` sends nothing. |

For non-interactive backup tests and restores, set `CASMUX_BACKUP_PASSWORD` to
the archive password. Restoring an encrypted scheduled backup also requires
`CASMUX_BACKUP_PASSWORD_NEW` for the new scheduled-backup password. Neither
value is logged. Interactive commands prompt when a required password is not
set.
