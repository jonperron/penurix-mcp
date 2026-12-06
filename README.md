# penurix-mcp

Stdio [MCP](https://modelcontextprotocol.io) server over the read-only
[penurix API](https://github.com/jonperron/penurix-api-rs) (French drug shortages,
ANSM data). It is a thin client: every tool returns the API's JSON body unaltered.

## Tools

| Tool | API call |
|---|---|
| `list_shortages(status?, domain?, q?)` | `GET /api/shortages` — `status` exact, `domain` and `q` case-insensitive substrings |
| `shortage_history(specialty)` | `GET /api/shortages/history?specialty=` |
| `list_domains()` | `GET /api/shortages/domains` |

API errors (non-2xx) and network errors come back as MCP tool errors with the
HTTP status and the API's `error` message.

## Configuration

| Variable | |
|---|---|
| `PENURIX_API_URL` | Required. Base URL of the API, e.g. `http://localhost:3002` |

## Usage

```bash
cargo build --release
claude mcp add penurix -e PENURIX_API_URL=http://localhost:3002 -- /path/to/penurix-mcp/target/release/penurix-mcp
```

Claude Desktop (`claude_desktop_config.json`):

```json
{
  "mcpServers": {
    "penurix": {
      "command": "/path/to/penurix-mcp/target/release/penurix-mcp",
      "env": { "PENURIX_API_URL": "http://localhost:3002" }
    }
  }
}
```

## Data attribution

The data comes from the [ANSM shortage table](https://ansm.sante.fr/disponibilites-des-produits-de-sante/medicaments)
and remains ANSM's. The [ANSM reuse terms](https://ansm.sante.fr/page/mentions-legales)
(article L. 322-1 of the CRPA) require any reuse to state the source and the
last-update date (`updatedDate` on each record), and to not alter the data or
distort its meaning. Responses carry an `attribution` object and the server
instructions tell the model the same. The MIT licence covers this code only.
