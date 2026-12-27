# casmux Project-Specific Rule Overrides (SPEC.md)

This file contains implementation rules that OVERRIDE the template (AI.md) or global conventions. SPEC.md > AI.md > global CLAUDE.md.

---

## Web Client

`server.address` defaults to `127.0.0.1` outside a container (overrides AI.md's `[::]`). The user may change it.

Login is AI.md's per-system-user `sys_` token; there is no option to turn it off. The WebSocket upgrade is authenticated by the login session cookie and checks `Origin`. A token is never accepted in a URL.

### Terminal connection

- Endpoint: `/ws`, one connection per attached browser
- Binary frames carry terminal input and output as raw bytes
- Text frames carry JSON control messages (`resize`, `ping`, `focus`)
- Ping/pong every 30s; reconnect with exponential backoff and jitter, 1s up to 30s
- Attaching in the browser never creates, restarts or ends a session
- Browser shortcuts stay with the browser; the casmux prefix key is captured only inside the terminal view

## Rule Overrides

### Client-side JavaScript

This permits the browser-side JavaScript that AI.md PART 15 requires or allows. It overrides PART 0's Rust-only source rule only for those browser assets, and it follows every file, size, security, accessibility, and progressive-enhancement limit in PART 15. It also overrides PART 15's closed JavaScript list and works-without-JavaScript rule only for the terminal view:

- Terminal grid rendering
- Keyboard event capture and forwarding
- WebSocket message handling

All other browser JavaScript follows PART 15, including its shared `app.js`, PWA service worker, interactive API documentation, and declared scoped files. Validation, authentication, session management, and other security decisions stay server-side.
