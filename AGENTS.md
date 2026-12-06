# AGENTS.md — penurix-mcp

Stdio MCP server, thin read-only client over the penurix HTTP API
(`~/penurix-api-rs`, see its `openapi.yaml`). Everything lives in `src/main.rs`.

## Rules

- Pass API responses through unaltered (ANSM attribution must reach the model).
- stdout is the MCP channel: log only to stderr.
- API and network failures are tool errors, never panics. No `unwrap()` outside tests.

## Commands

```bash
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Definition of done

- All four commands above pass.
- Smoke test: pipe `initialize`, `notifications/initialized`, `tools/list` into
  `target/debug/penurix-mcp` (no env needed: `PENURIX_API_URL` is only checked at
  tool-call time); the three tools are listed.

<!-- OPENWIKI:START -->

## OpenWiki

This repository has a generated `openwiki/` evidence index. It is optional just-in-time context, not required startup reading.

- Treat source code and tests as authoritative. A brief's unknowns and review items are verification gaps, not automatic requirements.
- Prefer the narrowest quiet validation that proves the changed behavior. Preserve complete failure output.

The scheduled OpenWiki GitHub Actions workflow refreshes the repository wiki. Do not hand-edit generated OpenWiki pages unless explicitly asked; prefer updating source code/docs and letting OpenWiki regenerate.

<!-- OPENWIKI:END -->
