# CLI reference

The current CLI stores session metadata and provides config, build and license
information. It does not attach to a session or run terminal processes.

## Commands

| Command | Behavior |
|---|---|
| `casmux list` | Lists saved sessions and their window counts, or prints `No sessions`. |
| `casmux new NAME [--cwd DIRECTORY]` | Saves session metadata with one `main` window and one pane. Defaults `--cwd` to the current directory and stores the current shell path as command metadata; it does not execute it. |
| `casmux rename OLD_NAME NEW_NAME` | Renames a saved session. |
| `casmux kill NAME` | Removes saved session metadata. It does not signal a running process. |
| `casmux config-path` | Prints the user configuration path. |
| `casmux default-config` | Prints the embedded configuration template. |
| `casmux about` | Prints version, commit, build epoch and the official site when configured. |
| `casmux licenses` | Prints the bundled license text. |

Session names must be 1–64 bytes and contain only ASCII letters, digits, `.`,
`_` or `-`.

## Interface mode

Without a subcommand, `display.mode` selects `auto`, `gui` or `tui`. The current
`auto` path uses the CLI scaffold. GUI and TUI are incomplete. Use
`casmux --help` for the current generated flags.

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
