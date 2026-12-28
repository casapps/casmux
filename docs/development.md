# Development guide

## Prerequisites

- Git
- Make
- Docker

Rust, Cargo and project tooling run inside the Docker image selected by the
Makefile. Do not run Cargo directly on the host.

## Build

```bash
git clone https://github.com/casapps/casmux.git
cd casmux
make build
```

The Makefile writes Cargo caches, build outputs and test coverage outside the
checkout under the project-scoped temporary directory.

## Testing and linting

Run the test target from the repository root. It runs formatting, Clippy,
dependency checks, coverage tests, Rust API docs, and binary checks:

```bash
make test
```

The targets use the Docker Rust toolchain. GUI work also needs separate X11 and
Wayland checks with the display socket and credentials forwarded into the
container. See [docker/README.md](https://github.com/casapps/casmux/blob/main/docker/README.md).

## Contributing

Keep changes aligned with `AI.md`, `IDEA.md` and `SPEC.md`. Update public docs
when commands, configuration, routes or supported behavior change. Do not
claim scaffolded behavior as available product functionality.

## Code style

Rust source is formatted and checked by the project's Docker-based targets.
Keep changes covered by tests for observable behavior, and keep generated
build artifacts out of the checkout.
