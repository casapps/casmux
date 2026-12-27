# API reference

The source tree contains an Axum router with public page and API route
declarations. The current CLI does not start that router, and the backend is
not a complete web application. These routes are therefore not a supported
runtime API yet.

## Declared API routes

The router declares versioned routes under `/api/{api_version}/server/`,
including public about, privacy, contact, help, terms, DPO, security,
preferences, health, reports, Swagger, GraphQL and MCP routes. It also declares
the convenience aliases `/api/healthz`, `/api/swagger`, `/api/graphql` and
`/api/mcp`.

The router also declares `POST /mcp` and browser WebSocket `GET /ws`. Their
presence in source does not mean authentication, persistence or terminal
attachment is implemented end to end.

## Implemented backend slice

The current public backend responds to the About, Terms and Help page/API
route identifiers and returns a not-found response for unsupported dispatches.
The remaining route identifiers are scaffolding. No OpenAPI contract or
GraphQL schema is currently published as an operational API.

## Interactive documentation

The source declares `/server/docs/swagger` and `/server/docs/graphql`, and
bundles local UI assets for both. The routes are not currently served by the
CLI application.
