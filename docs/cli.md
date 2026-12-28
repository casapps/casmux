# CLI reference

The CLI manages named per-user PTY instances and provides configuration, build
and license information. An instance starts a command in a PTY and exposes a
local socket protocol. The default invocation can attach to a socket and select
a workspace and pane.

## Commands

| Command | Behavior |
|---|---|
| `casmux list` | Lists registered instances, their liveness state and title, or prints `No instances`. |
| `casmux new NAME [--cwd DIRECTORY] [-- COMMAND ...]` | Launches a named PTY instance. Defaults `--cwd` to the current directory and starts the current shell when no command is supplied. |
| `casmux [--socket NAME] batch WORKSPACE PARENT_DIRECTORY [-- COMMAND ...]` | Creates or selects one pane for each immediate child directory and starts the command in each new pane. |
| `casmux [--socket NAME] repo` | Attaches to the pane named after the current repository in a workspace named after its push destination owner or organization. |
| `casmux rename OLD_NAME NEW_NAME` | Not implemented for live sockets; the command returns an error. |
| `casmux kill NAME` | Closes the named instance and its child process. |
| `casmux config-path` | Prints the user configuration path. |
| `casmux default-config` | Prints the embedded configuration template. |
| `casmux about` | Prints version, commit, build epoch and the official site when configured. |
| `casmux licenses` | Prints the bundled license text. |

Instance names must be 1–64 bytes and contain only ASCII letters, digits, `.`,
`_` or `-`.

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
`casmux --server user`. The public server page subset is available, while
authenticated instance switching and browser terminal workflows are
incomplete. GUI and TUI socket-management surfaces also lack the complete
workspace and pane workflows. Use `casmux --help` for the current generated
flags.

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
