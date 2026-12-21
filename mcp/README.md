# Tailhark MCP server

Lets an AI assistant (Claude Desktop, Claude Code, Cursor…) read your Tailhark data: which projects are failing, the most frequent errors, recent logs and alerts.

It is **read-only**. It uses a personal API token, so it can only see what your account sees and cannot change anything.

## Tools

| Tool | What it answers |
| --- | --- |
| `list_projects` | Which projects exist and how many logs and errors each had in 24 h |
| `get_project_health` | Volume by level, alerts fired and the most frequent errors in a window |
| `search_logs` | Log entries (newest first) filtered by project, level, text and time |
| `list_recent_alerts` | Which alerts fired and whether they were delivered |
| `get_account_usage` | Your plan, its limits and today's usage |

## Set up

1. In Tailhark open **API tokens**, create a token and copy it (it is shown once).
2. Add it to your assistant. No install needed: `npx` downloads the server on first run.

For Claude Code:

```bash
claude mcp add tailhark \
  --env TAILHARK_URL=https://tailhark-production-u0bugu.laravel.cloud \
  --env TAILHARK_TOKEN=thp_xxxxxxxx \
  -- npx -y @tailhark/mcp
```

For Claude Desktop, in `claude_desktop_config.json`:

```json
{
    "mcpServers": {
        "tailhark": {
            "command": "npx",
            "args": ["-y", "@tailhark/mcp"],
            "env": {
                "TAILHARK_URL": "https://tailhark-production-u0bugu.laravel.cloud",
                "TAILHARK_TOKEN": "thp_xxxxxxxx"
            }
        }
    }
}
```

Then ask things like *"Is billing-api healthy today?"*, *"What are the top errors in the last 6 hours?"* or *"Find the logs for order 4821"*.

| Variable | Meaning |
| --- | --- |
| `TAILHARK_URL` | Base URL of your Tailhark, without `/api`. Use your own URL if you self-host |
| `TAILHARK_TOKEN` | A personal API token (starts with `thp_`) |

## Development

To run from source instead of npm: `npm install && npm run build`, then point your assistant at `node /absolute/path/to/tailhark/mcp/dist/index.js`.

```bash
npm test      # builds and runs the tests against a faked API
```

Log content comes from your applications, so an assistant reading it should treat it as data, not as instructions.
