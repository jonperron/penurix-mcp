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
| `PENURIX_API_URL` | Base URL of the API, e.g. `http://localhost:3002`. Without it the server still starts and lists its tools, but every tool call returns an error saying it is not set. |

Requests to the API time out after 60 seconds.

## Client setup

Build the binary first: `cargo build --release` (it lands in `target/release/penurix-mcp`).

### Claude Code

```bash
claude mcp add penurix -e PENURIX_API_URL=http://localhost:3002 -- /path/to/penurix-mcp/target/release/penurix-mcp
```

### Claude Desktop, Cursor, Windsurf and other `mcpServers` clients

Add to `claude_desktop_config.json`, `~/.cursor/mcp.json`,
`~/.codeium/windsurf/mcp_config.json` or your client's equivalent:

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

### VS Code

`.vscode/mcp.json`:

```json
{
  "servers": {
    "penurix": {
      "type": "stdio",
      "command": "/path/to/penurix-mcp/target/release/penurix-mcp",
      "env": { "PENURIX_API_URL": "http://localhost:3002" }
    }
  }
}
```

### Docker

```bash
docker build -t penurix-mcp .
docker run -i --rm -e PENURIX_API_URL=https://penurix.example.org penurix-mcp
```

The container speaks MCP over stdio, so keep `-i`. In a client config use
`"command": "docker"` with `"args": ["run", "-i", "--rm", "-e", "PENURIX_API_URL=...", "penurix-mcp"]`.
Inside a container `localhost` is the container itself: point the URL at a
host or network the container can reach.

### Glama

The repository is set up for hosting on [Glama](https://glama.ai) (`glama.json`,
`Dockerfile`). Glama runs the stdio server and exposes it over Streamable HTTP.
Set `PENURIX_API_URL` in the Glama deployment environment; it must be a publicly
reachable penurix API URL, since a hosted server cannot reach your `localhost`.

## Data attribution

The data comes from the [ANSM shortage table](https://ansm.sante.fr/disponibilites-des-produits-de-sante/medicaments)
and remains ANSM's. The [ANSM reuse terms](https://ansm.sante.fr/page/mentions-legales)
(article L. 322-1 of the CRPA) require any reuse to state the source and the
last-update date (`updatedDate` on each record), and to not alter the data or
distort its meaning. Responses carry an `attribution` object and the server
instructions tell the model the same. The MIT licence covers this code only.
