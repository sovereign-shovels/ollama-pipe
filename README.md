# ollama-pipe

Unix pipes for local LLMs. `cat file | opipe summarize`

## Install

```bash
cargo install --git https://github.com/sovereign-shovels/ollama-pipe
```

## Usage

Pipe any text into `opipe` and pick a subcommand:

```bash
# Summarize a log file
cat production.log | opipe summarize

# Review a diff
git diff | opipe review

# Extract structured data
cat invoices.txt | opipe json --schema '{date, amount, vendor}'

# Convert to bullets
cat notes.md | opipe bullets

# Clean up a transcript
cat meeting.txt | opipe transcript

# Fix grammar
cat draft.md | opipe fix-grammar
```

## Flags

| Flag | Description |
|------|-------------|
| `--model` | Override model (default: `llama3.2`) |
| `--endpoint` | Override endpoint (default: `http://localhost:11434/v1`) |
| `--system-prompt` | Custom system prompt |
| `--temperature` | Sampling temperature |
| `--cache` | Enable SQLite response cache |
| `--no-cache` | Disable cache |
| `--json` | Force valid JSON output |

## Environment Variables

- `OLLAMA_PIPE_ENDPOINT` — override endpoint
- `OLLAMA_PIPE_MODEL` — override model
- `OLLAMA_PIPE_API_KEY_ENV` — name of env var holding the API key

## License

Apache 2.0

## Disclaimer

This is a community project and is not affiliated with Ollama.
