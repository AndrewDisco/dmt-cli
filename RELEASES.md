# Release plan

[Changelog](CHANGELOG.md) · [Published releases](https://github.com/ipto-ai/dmt-cli/releases) · [All IPTO projects](https://github.com/ipto-ai/.github/blob/main/RELEASES.md)

## [v0.1.0-alpha.2](https://github.com/ipto-ai/dmt-cli/releases/tag/v0.1.0-alpha.2) — 2026-12-29

Includes IPTO Network metadata previews, shared desktop storage and whole-cent price handling. Connected supplier commands await deployment of the v1 API. See the [changelog](CHANGELOG.md) for details.

## Follow-up for [v0.1.0-alpha.2](https://github.com/ipto-ai/dmt-cli/milestone/1) — Make the assistant’s verdict reproducible

Compare CLI and MCP mismatch explanations and demonstrate how a fixed snapshot behaves after the source changes.

- [#4: Add a skill evaluation for mismatched deliveries](https://github.com/ipto-ai/dmt-cli/issues/4)
- [#9: Test the fixed snapshot after source data changes](https://github.com/ipto-ai/dmt-cli/issues/9)
- [#10: Make delivery mismatches consistent across MCP and CLI](https://github.com/ipto-ai/dmt-cli/issues/10)

## [v0.1.0-alpha.3](https://github.com/ipto-ai/dmt-cli/milestone/2) — Make setup repeatable

Validate the bundled skill, exercise an explicit verification-only client configuration and test graceful cancellation.

- [#5: Validate the skill manifest and bundled instructions in CI](https://github.com/ipto-ai/dmt-cli/issues/5)
- [#42: Generate a reviewable Codex TOML example for delivery verification](https://github.com/ipto-ai/dmt-cli/issues/42)
- [#11: Exercise graceful MCP shutdown and cancellation](https://github.com/ipto-ai/dmt-cli/issues/11)

## Before publishing

Run repository tests and the affected interoperability checks. Test the distributed artifact on supported platforms, record known limitations, and verify the release downloads and checksums. Reconcile contributor credit, move only shipped changes from Unreleased into a dated entry, link the tag and move unfinished issues before closing the milestone.
