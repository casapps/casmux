# Implementation Backlog

The current source is an initial scaffold. None of the product surfaces or
runtime behavior is complete against the current AI.md and IDEA.md contracts.

## Runtime and local session core

- [ ] Align configuration, platform paths, runtime selection, startup, shutdown,
  logging, security boundaries, and shared domain modules with AI.md PARTS 0–5.
- [ ] Implement per-user named instances, the `{internal_name}_server.sock`
  discovery registry, private `{name}.sock` IPC, peer ownership checks,
  heartbeats, stale-record handling, and crash-safe registry persistence.
- [ ] Implement portable PTY lifecycle and terminal byte streams for panes,
  including launch, attach, detach, resize, signal, close, and process status.
- [ ] Persist socket, workspace, pane, layout, command, agent, notification,
  and recovery state with atomic writes and the required restore behavior.
- [ ] Implement workspace and pane lifecycle, split/move/join/break/clone,
  ordering, layouts, zoom, copy mode, scrollback, mouse, clipboard, prefix,
  synchronized input, status, notifications, and workspace presets.

## CLI, TUI, GUI, and coding agents

- [ ] Implement AI.md PART 8's CLI flags, commands, output, shell completions,
  configuration, display detection, responsive TUI/GUI behavior, and docs.
- [ ] Implement IDEA.md's socket/workspace/pane selection, batch child-directory
  operation, `casmux repo` shortcut, and existing-target behavior.
- [ ] Build interactive GUI, TUI, and CLI surfaces over the shared session core;
  verify both X11 and Wayland GUI backends.
- [ ] Add selectable, locally bundled Nerd Font families for app-rendered
  terminal and GUI surfaces (Source Code Pro/SauceCodePro, Space Mono, Ubuntu
  Mono, Noto Sans Mono, and Nerd Fonts Symbols Only); verify per-file licenses,
  attribution, fallback, and user font preferences. External-terminal TUI
  rendering uses the terminal's own font.
- [ ] Implement local agent lifecycle, input, grouping, broadcast, and
  best-effort state detection for known and unknown CLI agents.
- [ ] Complete Linux, macOS, Windows, and BSD target support and terminal
  workflows within AI.md's supported target matrix.

## Server and web application

- [ ] Implement the per-user server, authentication, HTTP/API middleware,
  health/version routes, security headers, rate limits, and documented API
  contracts from AI.md PARTS 9–14 and IDEA.md/SPEC.md.
- [ ] Implement the authenticated instance switcher and browser terminal with
  the `/ws` contract in SPEC.md, without allowing attachment to create or end
  an instance.
- [ ] Implement every baseline server page, page registry, page/API pairing,
  shared page shell, responsive themes, accessibility, PWA behavior, and the
  Part 15 JavaScript constraints and SPEC.md exception.
- [ ] Implement the mandatory database, security, logging, TLS, backup,
  update, notification, scheduler, metrics, service, and local-access behavior
  required by AI.md; omit only features AI.md explicitly gates on IDEA.md.
- [ ] Verify that no undeclared optional feature, route, table, or UI is shipped.

## Build, tests, CI, and documentation

- [ ] Align Cargo, Makefile, Docker, release metadata, licenses, packaging, and
  project structure with the current AI.md Parts 1, 3, 6, and 7.
- [ ] Add the required unit, integration, browser, container, and service tests
  for observable AI.md rules, plus the prescribed coverage and security gates.
- [ ] Add and verify the GitHub CI/CD workflows, release automation, license
  checks, dependency updates, secret scanning, and static-binary checks.
- [ ] Bring README, help output, shell completions, configuration docs, API
  docs, security docs, and all other user-facing documentation into sync with
  implemented behavior.
- [ ] Revisit the `cargo audit` unmaintained dependency warnings for
  `basic-toml` 0.1.10 (RUSTSEC-2026-0374), `ttf-parser` 0.25.1
  (RUSTSEC-2026-0192), and `unsafe-libyaml` 0.2.11 (RUSTSEC-2024-0449).
  No fixed upgrade is currently available for these warnings.
- [ ] Remove generated build and temporary artifacts from the project tree and
  verify all remaining AI.md checklist items against the current file.
