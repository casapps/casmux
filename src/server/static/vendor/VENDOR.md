# Vendored browser assets

| Name | Version | License | Served files | Loaded by |
|---|---:|---|---|---|
| `@xterm/xterm` | `6.0.0` | MIT | `terminal/xterm.js`, `terminal/xterm.css`, `terminal/LICENSE.xterm` | Homepage terminal |
| `@xterm/addon-fit` | `0.11.0` | MIT | `terminal/addon-fit.js`, `terminal/LICENSE.addon-fit` | Homepage terminal |
| `swagger-ui-dist` | `5.17.14` | Apache-2.0 | `swagger-ui/swagger-ui-bundle.js`, `swagger-ui/swagger-ui.css`, `swagger-ui/LICENSE` | Swagger UI page |
| GraphiQL browser bundle | Version not embedded in bundle | MIT | `graphiql/graphiql.min.js`, `graphiql/graphiql.min.css`, `graphiql/LICENSE` | GraphiQL page |
| React | `18.2.0` | MIT | `graphiql/react.production.min.js`, `graphiql/REACT-LICENSE` | GraphiQL page |
| ReactDOM | `18.2.0` | MIT | `graphiql/react-dom.production.min.js`, `graphiql/REACT-LICENSE` | GraphiQL page |
| GraphQL | `16.0.0` | MIT | `graphiql/GRAPHQL-LICENSE` | GraphiQL page |

| Package | Source archive | SHA-512 SRI |
|---|---|---|
| `@xterm/xterm` | `https://registry.npmjs.org/@xterm/xterm/-/xterm-6.0.0.tgz` | `sha512-TQwDdQGtwwDt+2cgKDLn0IRaSxYu1tSUjgKarSDkUM0ZNiSRXFpjxEsvc/Zgc5kq5omJ+V0a8/kIM2WD3sMOYg==` |
| `@xterm/addon-fit` | `https://registry.npmjs.org/@xterm/addon-fit/-/addon-fit-0.11.0.tgz` | `sha512-jYcgT6xtVYhnhgxh3QgYDnnNMYTcf8ElbxxFzX0IZo+vabQqSPAjC3c1wJrKB5E19VwQei89QCiZZP86DCPF7g==` |

| Served file | Upstream archive path | Size |
|---|---|---:|
| `terminal/xterm.js` | `@xterm/xterm/package/lib/xterm.js` | 488,663 bytes |
| `terminal/xterm.css` | `@xterm/xterm/package/css/xterm.css` | 7,112 bytes |
| `terminal/addon-fit.js` | `@xterm/addon-fit/package/lib/addon-fit.js` | 1,521 bytes |
| `terminal/LICENSE.xterm` | `@xterm/xterm/package/LICENSE` | 1,261 bytes |
| `terminal/LICENSE.addon-fit` | `@xterm/addon-fit/package/LICENSE` | 1,103 bytes |
| `swagger-ui/swagger-ui-bundle.js` | `swagger-ui-dist@5.17.14/package/swagger-ui-bundle.js` | 1,452,753 bytes |
| `swagger-ui/swagger-ui.css` | `swagger-ui-dist@5.17.14/package/swagger-ui.css` | 152,071 bytes |
| `swagger-ui/LICENSE` | `swagger-ui-dist@5.17.14/package/LICENSE` | 11,358 bytes |
| `graphiql/graphiql.min.js` | GraphiQL browser bundle; SHA-256 `22faab94067b695e5f7959619fbe686ebcc8955002a0c97d986bcbba4ad4bc2c` | 3,513,580 bytes |
| `graphiql/graphiql.min.css` | GraphiQL browser bundle | 425,367 bytes |
| `graphiql/react.production.min.js` | React 18.2.0 production bundle | 10,737 bytes |
| `graphiql/react-dom.production.min.js` | ReactDOM 18.2.0 production bundle | 131,882 bytes |
| `graphiql/LICENSE` | GraphQL Contributors license notice | 1,072 bytes |
| `graphiql/REACT-LICENSE` | React license | 1,086 bytes |
| `graphiql/GRAPHQL-LICENSE` | GraphQL license | 1,072 bytes |

The served terminal bundle includes screen-reader mode. The fit addon provides
terminal fitting and resize support. Clipboard and link addons are not included.
