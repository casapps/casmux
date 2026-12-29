# Implementation Backlog

The implementation has substantial working slices, but the remaining items
below are still required to meet the current AI.md and IDEA.md contracts.

## Dependency Order

1. Finish shared instance, workspace, pane, persistence and IPC contracts before
   wiring the CLI, TUI, GUI or browser terminal to them.
2. Finish CLI, TUI and GUI operations against the shared runtime before
   exposing those operations through authenticated server routes.
3. Finish server configuration, identity, authorization, middleware and API
   behavior before calling the web pages or browser terminal operational.
4. Align release and packaging workflows with the completed app interfaces and
   supported platform matrix.
5. Sync user documentation to implemented behavior, then run the complete app,
   docs, build, lint and CI verification gates.

## Runtime and local session core

- [ ] Align configuration, platform paths, runtime selection, startup, shutdown,
  logging, security boundaries, and shared domain modules with AI.md PARTS 0–5.
- [ ] Implement per-user named instances, the `{internal_name}_server.sock`
  discovery registry, private `{name}.sock` IPC, peer ownership checks,
  heartbeats, stale-record handling, and crash-safe registry persistence.
- [ ] Complete portable PTY lifecycle and terminal byte streams for panes,
  including per-pane attach, launch, detach, resize, signal, close, and process
  status across every supported OS.
- [ ] Persist socket, workspace, pane, layout, command, agent, notification,
  and recovery state with atomic writes and the required restore behavior.
- [ ] Implement workspace and pane lifecycle, split/move/join/break/clone,
  ordering, layouts, zoom, copy mode, scrollback, mouse, clipboard, prefix,
  synchronized input, status, notifications, and workspace presets.

## CLI, TUI, GUI, and coding agents

- [ ] Implement AI.md PART 8's remaining CLI commands and output, shell
  completions, configuration, display detection, responsive TUI/GUI behavior,
  and docs.
- [ ] Complete the remaining IDEA.md socket/workspace/pane lifecycle workflows
  on the shared runtime and expose them across the CLI, TUI, GUI, and web UI.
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

- [ ] Implement the primary and linked owner-token lifecycle from AI.md PART 8,
  including setup, listing, reveal, rotation, revocation, expiry, CSRF, rate
  limits, auditing, and web/API route parity.
- [ ] Implement the per-user server, authentication, HTTP/API middleware,
  health/version routes, security headers, rate limits, and documented API
  contracts from AI.md PARTS 9–14 and IDEA.md/SPEC.md.
- [ ] Implement the authenticated instance switcher and browser terminal with
  the `/ws` contract in SPEC.md, without allowing attachment to create or end
  an instance.
- [ ] Implement every baseline server page, page registry, page/API pairing,
  shared page shell, responsive themes, accessibility, PWA behavior, and the
  Part 15 JavaScript constraints and SPEC.md exception.
- [ ] Add API text-serializer metadata for declared field order and the
  optional primary-value field; the shared formatter currently serializes
  object fields in the JSON map's order and does not declare primary values.
- [ ] Resolve the AI.md `server/reports` text response conflict: it requires
  `204 No Content` while the generic text serializer requires `OK: {message}`
  for successful no-data responses. Keep 204 bodyless until the template is
  corrected.
- [ ] Expand response-form integration coverage beyond health and API helper
  unit tests to verify each supported page/API handler's browser HTML or JSON,
  text-browser no-JS HTML, HTTP-tool text, and explicit Accept behavior.
- [ ] Implement the mandatory database, security, logging, TLS, backup,
  update, notification, scheduler, metrics, service, and local-access behavior
  required by AI.md; omit only features AI.md explicitly gates on IDEA.md.
- [ ] Finish and verify remote-primary recovery semantics: return the required
  503 `MAINTENANCE` response while a full sync runs, preserve idempotence if a
  remote commit succeeds but the mirror commit fails, complete secret-rotation
  integration, and emit the specified degraded/recovered audit, log and
  notification events. Normal remote writes, offline journal replay, conflict
  handling and the AI-named core schema are now wired, but this is not complete
  until all failure paths and recovery transitions are covered.
- [ ] Complete update staging, readiness, rollback, and service integration for
  all supported operating systems and modes.
- [ ] Verify that no undeclared optional feature, route, table, or UI is shipped.

## Build, tests, CI, and documentation

- [ ] Align Cargo, Makefile, Docker, release metadata, licenses, packaging, and
  project structure with the current AI.md Parts 1, 3, 6, and 7.
- [ ] Add the required unit, integration, browser, container, and service tests
  for observable AI.md rules, plus the prescribed coverage and security gates.
- [ ] Establish the exact upstream release provenance and source integrity for
  the existing GraphiQL browser bundle; its current bundle does not identify a
  release version, so it cannot yet be verified as a pinned release.
- [ ] Complete and verify equivalent GitHub, GitLab, Gitea, Forgejo, and Jenkins
  workflows, release automation, license checks, Renovate updates, secret
  scanning, workflow policy, and static-binary checks.
- [ ] Bring README, help output, shell completions, configuration docs, API
  docs, security docs, and all other user-facing documentation into sync with
  implemented behavior.
- [ ] Revisit the `cargo audit` unmaintained dependency warnings for
  `basic-toml` 0.1.10 (RUSTSEC-2026-0374), `ttf-parser` 0.25.1
  (RUSTSEC-2026-0192), and `unsafe-libyaml` 0.2.11 (RUSTSEC-2024-0449).
  No fixed upgrade is currently available for these warnings.
- [ ] Remove generated build and temporary artifacts from the project tree and
  verify all remaining AI.md checklist items against the current file.
