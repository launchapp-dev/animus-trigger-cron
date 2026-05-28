# animus-trigger-cron

Cron and fixed-interval trigger backend for [Animus](https://github.com/launchapp-dev/animus-cli).

## What this is

`animus-trigger-cron` emits `TriggerEvent` records on a schedule. Use it for
maintenance workflows, periodic audits, status rollups, and any task that
should enter Animus without a human or webhook.

The plugin speaks the Animus stdio JSON-RPC protocol through
`animus-plugin-runtime`, supports `--manifest`, and implements:

- `trigger/schema`
- `trigger/watch`
- `health/check`

## Configuration

| Env var | Default | Purpose |
| --- | --- | --- |
| `ANIMUS_CRON_EXPRESSION` | unset | Cron expression with a seconds field. Takes precedence over interval mode. |
| `ANIMUS_CRON_INTERVAL_SECONDS` | `300` | Fixed interval in seconds when no cron expression is set. |
| `ANIMUS_CRON_EVENT_KIND` | `cron.tick` | Event kind emitted to workflows. |
| `ANIMUS_CRON_PAYLOAD` | `{}` | JSON object merged into each event payload. |

## Install

```bash
animus plugin install launchapp-dev/animus-trigger-cron
```

## Smoke Test

```bash
cargo build --release
./target/release/animus-trigger-cron --manifest
```

## License

MIT.
