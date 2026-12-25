# Implementation Backlog

The project scaffold follows AI.md PARTS 0–5. Product behavior in IDEA.md
remains unfinished until these items are implemented and verified.

## Session core

- [ ] Implement a per-user local server and IPC client with protected runtime
  sockets or named pipes, server discovery, lifecycle management, and health
  reporting.
- [ ] Implement the optional browser client and its authenticated session
  controls. Define its routes and login/session security behavior before
  exposing the listener.
- [ ] Add portable PTY process management so sessions, windows, and panes can
  start, attach, detach, resize, signal, and send input to shells and commands.
- [ ] Persist live layouts and process metadata safely; implement atomic
  snapshots, crash recovery, restore choices, and clean shutdown.
- [ ] Implement session, window, and pane operations, including split, move,
  join, break, clone, reorder, zoom, layouts, and consistent scoped numbering.

## Interaction and built-in features

- [ ] Build interactive GUI, TUI, and CLI surfaces on the shared session core,
  with automatic mode selection and X11 and Wayland support.
- [ ] Add keyboard and mouse controls, prefix handling, copy mode, scrollback,
  clipboard integration, nested use, synchronized input, and target selection.
- [ ] Add adaptive status, activity and bell monitoring, desktop notifications,
  notification history, Git and process indicators, and optional status data.
- [ ] Add customizable presets and built-in equivalents of the common
  multiplexer plugins identified in IDEA.md.

## Agent workflows and portability

- [ ] Add agent start, stop, input, grouping, broadcast, and best-effort state
  detection for known and unknown command-line agents.
- [ ] Complete supported-platform builds and exercise Linux, macOS, Windows,
  and BSD terminal workflows plus X11 and Wayland GUI backends.
- [ ] Revisit `ttf-parser` 0.25.1 when a maintained compatible release or
  replacement is available; `cargo audit` currently reports it unmaintained
  and reports no fixed upgrade.
- [ ] Verify default configuration, per-user paths, process trust boundaries,
  packaged binary behavior, and user-facing documentation against the
  implemented product.
