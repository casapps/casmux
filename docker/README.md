# Docker development

Run `make test`, `make lint`, or `make build` from the repository root. These
targets use the maintained Rust toolchain image and keep Cargo output under
the project-scoped temporary directory.

The Compose files are intended for human use. `docker-compose.dev.yml` starts
the development toolchain, `docker-compose.test.yml` runs the test suite, and
`docker-compose.yml` describes the runtime image.

For GUI work, forward the host display socket and credentials into a container.
Use a scoped X11 grant and revoke it after use. Wayland runs mount the selected
compositor socket and set `WAYLAND_DISPLAY` and `XDG_RUNTIME_DIR` in the
container.
