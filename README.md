# penurix-mcp

**TL;DR for humans:** an [MCP](https://modelcontextprotocol.io) server that lets
an AI assistant look up current French drug shortages (ANSM data) through the
[penurix API](https://github.com/jonperron/penurix-api-rs). You need a running
penurix API. Install: `cargo build --release`, then
`claude mcp add penurix -e PENURIX_API_URL=http://localhost:3002 -- ./target/release/penurix-mcp`.

It is a thin stdio client: every tool returns the API's JSON body unaltered,
including its ANSM `attribution` object.

## Tools

| Tool | What it does | Parameters |
|---|---|---|
| `penurix_list_shortages` | Search current shortages, one record per specialty at its latest status. Start here. | `status?` exact, one of `Tension d'approvisionnement`, `Rupture de stock`, `Remise à disposition`, `Arrêt de commercialisation` (anything else is an error), `domain?` and `q?` case-insensitive substrings |
| `penurix_shortage_history` | Full status history of one specialty, newest first. | `specialty`: exact name from a `penurix_list_shortages` result |
| `penurix_list_domains` | Sorted medical domains present in current shortages. | none |

All tools are read-only. API errors (non-2xx), network errors, empty parameters
and a missing `PENURIX_API_URL` come back as MCP tool errors (`isError`) with a
message saying what to fix.

## Configuration

| Variable | Required | Description |
|---|---|---|
| `PENURIX_API_URL` | Yes, for tool calls | Base URL of the API, e.g. `http://localhost:3002`. Without it the server still starts and lists its tools, but every tool call returns an error saying it is not set. |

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

## Docker

```bash
docker build -t penurix-mcp .
docker run -i --rm -e PENURIX_API_URL=https://penurix.example.org penurix-mcp
```

The container speaks MCP over stdio, so keep `-i`. In a client config use
`"command": "docker"` with `"args": ["run", "-i", "--rm", "-e", "PENURIX_API_URL=...", "penurix-mcp"]`.
Inside a container `localhost` is the container itself: point the URL at a
host or network the container can reach.

Released images are published to `ghcr.io/jonperron/penurix-mcp` (tags `X.Y.Z` and `X.Y`),
so `docker pull ghcr.io/jonperron/penurix-mcp` works without building.

## Glama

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

## Development

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

See [AGENTS.md](AGENTS.md) for the rules and the stdio smoke test.
