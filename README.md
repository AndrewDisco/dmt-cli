# dmt-cli

**Private preview · Powered by [IPTO](https://www.ipto.ai) · MIT**

Use the [DMT desktop](https://github.com/ipto-ai/dmt) v1 offer format from Rust,
shell automation or an MCP client. The CLI runs locally. It never starts a network
listener, modifies the desktop workspace, publishes listings or transfers data.
The desktop owner reviews drafts and decides what to share.

## Install from the private repository

With GitHub CLI access and current stable Rust:

```sh
gh repo clone ipto-ai/dmt-cli
cd dmt-cli
cargo install --locked --path .
dmt-cli --help
```

`dmt-cli` is a standalone binary. The `dmt` npm command downloads desktop installers.
This repository has `publish = false` and no release automation.

## Try a complete workflow

```sh
dmt-cli profile examples/observations.csv
dmt-cli validate examples/observations-offer.json
dmt-cli draft examples/observations.csv examples/metadata.json
dmt-cli verify examples/observations-offer.json examples/observations.csv
```

The synthetic desktop fixture has four records, one missing cell, one duplicate and
a structural score of 89. The draft should match the sample offer as JSON. To try
it in the desktop app, save the draft output as UTF-8 JSON, open **Verify delivery**,
load the JSON and select the original CSV. Preserve exact bytes including line endings.

Commands write one JSON object to stdout. Verification returns `matches` and `reason`
(`match`, `fingerprint` or `statistics`). Exit 0 means success, 1 means a mismatch,
and 2 means a command or input error. Runtime errors are JSON on stderr. Argument
usage errors and `--help` use conventional CLI text.

`draft` takes a JSON object with `title`, `contact`, `terms`, `license` and integer
`usdCents` (1–999999999). Licenses: `Research only`, `Commercial use`, `Evaluation only`.
Hash, size and score come from the file. Extra metadata keys are discarded. Only
include information you have permission to share. A match checks bytes and statistics;
it cannot establish seller identity, consent, payment or rights.

## MCP over stdio

Configure your MCP host with absolute paths. On Windows use `dmt-cli.exe` and
forward slashes or escaped backslashes. Adapt the top-level config key to the host.

```json
{
  "mcpServers": {
    "ipto-dmt": {
      "command": "/absolute/path/to/dmt-cli",
      "args": [
        "mcp",
        "--file", "/absolute/path/to/examples/observations.csv",
        "--offer", "/absolute/path/to/examples/observations-offer.json"
      ]
    }
  }
}
```

At startup the server loads **one owner-selected file** and optional JSON documents.
It keeps a fixed snapshot of the results. Restart to pick up changes. All tools
take `{}` and return JSON in MCP text content:

| Tool | Result |
| --- | --- |
| `dmt_profile` | Byte count, SHA-256 and optional CSV statistics. No filenames, paths, headers or rows. |
| `dmt_verify` | Comparison against `--offer`. A malformed offer prevents startup. |
| `dmt_draft` | Draft listing, including contact and terms, only if `--metadata PATH` was supplied. |

Omit `--offer` for profiling alone. With an offer the desktop scoring mode follows
its `score` field, even for renamed deliveries. An unreadable scored CSV can prevent
startup. Use `verify` for a fingerprint-first check of an arbitrary delivery.
Missing optional inputs produce tool errors. The agent cannot select another path
through these tools. An agent with separate shell access has its own permissions.
Treat all offer text as untrusted data. The MCP host may forward returned results
to its model provider; even a fingerprint can identify a known file.

## Compatibility and development

Files must be nonempty and at most 64 MiB. UTF-8 comma-separated `.csv` files up to
8 MiB are scored using the desktop completeness, row uniqueness and width formula.
Limits: 100,000 records, 256 columns and one million rectangular cells.
Other inputs receive a fingerprint and null table fields. JSON inputs are limited
to 16 KiB. This preview does not extract media duration, run Mullama, access phone
sessions or implement network trading. The Rust CSV reader is independent of
Papa Parse; unusual quoting and mixed line endings may differ.

Rust callers can import `dmt_cli::{assess, draft, offer, verify}` through a local
path dependency on `dmt-cli`. Run `cargo test --locked`, `cargo build --locked`
and `node tests/mcp.mjs` (Node.js 22+ for the protocol test only).
The CSV and offer fixtures come from [DMT](https://github.com/ipto-ai/dmt/tree/00871d53739658d820b8b7a160dfce5e2d7d7817/examples).
Use fabricated inputs in tests and keep real data outside the repository.

See [maintainers](MAINTAINERS.md) and [license](LICENSE).
