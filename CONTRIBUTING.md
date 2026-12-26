# Contributing to dmt-cli

Start with [good first issues](https://github.com/ipto-ai/dmt-cli/issues?q=is%3Aopen+label%3A%22good+first+issue%22)
or [all open work](https://github.com/ipto-ai/dmt-cli/issues). Comment on one ticket with
your approach and wait for coordination before starting a large change.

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
