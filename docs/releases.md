# Publishing a DMT CLI preview

1. Verify a clean working tree, the Cargo version and lockfile, the desktop
   fixtures, the embedded skill and both README screenshots. Update the
   changelog and download URLs. Run the checks in [CONTRIBUTING](../CONTRIBUTING.md).
2. Run `gh workflow run release.yml` with no inputs to test all five targets
   without publishing. Verify that the platform packages contain matching
   binaries and that no private paths or data are bundled.
3. After maintainer approval, tag the reviewed commit `v<VERSION>`. The
   packaging workflow stages a draft prerelease. If a packaging job fails,
   fix the workflow on main and dispatch it with `-f release_tag=v<VERSION>`
   to rebuild the original source. Never move a published tag.
4. Download the draft into a clean directory with `gh release download v<VERSION>`.
   Check all 14 files against `SHA256SUMS` and the GitHub asset digests.
   Try the extracted binary, skill bundle, installed npm wrapper and generated
   MCP config. Review the release notes and explicitly publish the draft.
5. In the checkout with matching Cargo dependency metadata, run
   `node scripts/index-crate.mjs /path/to/verified/downloads`. Check that
   the new index line matches the packaged Cargo.toml, then commit the
   append-only index and README links. Verify an anonymous Cargo install
   at the exact version. The public index uses GitHub Releases as its
   download source; npm archives are installed by URL.

Do not attach a replacement binary to an existing release. A corrected
binary needs a new version, new checksums and a new index entry.
