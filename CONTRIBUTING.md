# Contributing to dmt-cli

Start with [good first issues](https://github.com/ipto-ai/dmt-cli/issues?q=is%3Aopen+label%3A%22good+first+issue%22)
or [all open work](https://github.com/ipto-ai/dmt-cli/issues). Comment on one ticket with
your approach and wait for coordination before starting a large change.

## Contributor roadmap

| Area | First contribution | Follow-up |
| --- | --- | --- |
| [Agent Skill](https://github.com/ipto-ai/dmt-cli/labels/agent%20skills) | [Walk through a delivery](https://github.com/ipto-ai/dmt-cli/issues/1) | [Evaluate mismatch handling](https://github.com/ipto-ai/dmt-cli/issues/4) |
| [MCP](https://github.com/ipto-ai/dmt-cli/labels/mcp) | [Describe configured inputs](https://github.com/ipto-ai/dmt-cli/issues/6) | [Structured results](https://github.com/ipto-ai/dmt-cli/issues/7) |
| [Shell](https://github.com/ipto-ai/dmt-cli/labels/cli) | [Exit code examples](https://github.com/ipto-ai/dmt-cli/issues/12) | [JSON usage errors](https://github.com/ipto-ai/dmt-cli/issues/13) |
| [Profiling](https://github.com/ipto-ai/dmt-cli/labels/profiling) | [CSV size boundary](https://github.com/ipto-ai/dmt-cli/issues/17) | [Parser parity](https://github.com/ipto-ai/dmt-cli/issues/18) |
| [Offers](https://github.com/ipto-ai/dmt-cli/labels/offers) | [Unicode limits](https://github.com/ipto-ai/dmt-cli/issues/22) | [JSON Schema](https://github.com/ipto-ai/dmt-cli/issues/23) |
| [Packaging](https://github.com/ipto-ai/dmt-cli/labels/packaging) | [Verification guide](https://github.com/ipto-ai/dmt-cli/issues/27) | [Clean Debian installation](https://github.com/ipto-ai/dmt-cli/issues/29) |
| [Integration](https://github.com/ipto-ai/dmt-cli/labels/integration) | [Renamed delivery test](https://github.com/ipto-ai/dmt-cli/issues/31) | [Desktop compatibility](https://github.com/ipto-ai/dmt-cli/issues/32) |
| [Proposed seller workflows](https://github.com/ipto-ai/dmt-cli/labels/seller%20workflows) | [Consent boundaries](https://github.com/ipto-ai/dmt-cli/issues/35) | [Withdrawal scenario](https://github.com/ipto-ai/dmt-cli/issues/38) |

## Checks

Use stable Rust and Node 22+ for the MCP client tests. Run:

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
node tests/mcp.mjs
```

Keep the library in `src/lib.rs` compatible with the [desktop implementation](https://github.com/ipto-ai/dmt/blob/main/src/profile.js).
The CLI and MCP adapter live in `src/main.rs`. Preserve JSON stdout and MCP framing.
Use only fabricated inputs. Keep local paths, credentials, customer data and live
session links out of commits, screenshots, logs and issues. Avoid broadening the
agent's access. Sharing and approvals stay with the owner.

For screenshots, provide `playwright-core` on the Node module path and Chrome,
then run `node scripts/screenshots.cjs` after building. Review both images for privacy.

Include `Closes #NUMBER`, the behavior change, test results and any platform
limitations in your PR. Contributions are MIT licensed.
