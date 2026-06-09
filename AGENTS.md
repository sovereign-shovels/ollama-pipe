# AGENTS.md — ollama-pipe

## Project Context

`ollama-pipe` is a Rust CLI in the sovereign-shovels portfolio. It pipes stdin to a local LLM (Ollama/OpenAI-compatible) and writes stdout. It is designed to feel like a native Unix tool.

## Philosophy

- **Sovereign-by-construction**: BYO API key, local-first, no telemetry, no required sign-up.
- **No hardcoded secrets**. No phone-home. Default endpoint is `localhost:11434`.
- **Single binary, zero config by default**.
- **Apache 2.0** licensed.

## Architecture

- `main.rs` — CLI (clap), stdin/stdout plumbing, subcommand dispatch.
- `config.rs` — Env/file config loader.
- `provider.rs` — OpenAI-compatible chat client.
- `cache.rs` — Local-only SQLite cache.

## 18 Universal No-Nos

1. Never add telemetry, analytics, or phone-home behavior.
2. Never hardcode API keys, tokens, or secrets.
3. Never require a sign-up or account to use the tool.
4. Never sync local cache or data to a remote server.
5. Never change the default endpoint to a proprietary cloud service.
6. Never add auto-update checks that leak usage metadata.
7. Never collect or log user input without explicit opt-in.
8. Never introduce network calls outside the configured provider endpoint.
9. Never store credentials in plain text on disk.
10. Never add DRM, license enforcement, or usage restrictions.
11. Never break the Unix pipe contract (stdin → stdout, stderr for diagnostics).
12. Never require a config file to run.
13. Never bloat the binary with unnecessary heavy dependencies.
14. Never modify the user's shell config without explicit consent.
15. Never add hidden subcommands or backdoors.
16. Never use globals or singletons for mutable state.
17. Never ignore Rust safety rules (unwrap sparingly, propagate errors).
18. Never commit build artifacts, secrets, or cache files to version control.

## Cache Rules

- Cache is local-only. Never sync cache to remote.
- Cache key = SHA-256 of `(model + "\0" + system_prompt + "\0" + user_content)`.
- Stored in `~/.cache/ollama-pipe/cache.db` (or `$XDG_CACHE_HOME`).

## Testing

- Unit tests in each module.
- Integration tests via `std::process::Command` pipe chains.
- CI runs on Ubuntu, macOS, and Windows.
