// Opt-in: run from the checkout root. See README for the isolated npm install.
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const prefix = process.argv[2];
const binary = resolve(process.argv[3] ?? `target/debug/dmt-cli${process.platform === "win32" ? ".exe" : ""}`);
const folder = mkdtempSync(join(tmpdir(), "dmt inspector "));
let stage = "setup";
function check(ok) {
  if (!ok) throw new Error();
}
try {
  const root = resolve(prefix, "node_modules/@modelcontextprotocol/inspector");
  const pkg = JSON.parse(readFileSync(join(root, "package.json")));
  check(pkg.version === "2.21.0");
  const version = spawnSync(binary, ["--version"], { encoding: "utf8", timeout: 5000 });
  check(version.status === 0 && /^dmt-cli [0-9a-z.-]+\s*$/i.test(version.stdout));
  const file = join(folder, "sample.csv");
  const sample = readFileSync("examples/observations.csv");
  writeFileSync(file, sample);
  function run(tool, expected = 0) {
    stage = tool ?? "discovery";
    const args = [join(root, pkg.bin["mcp-inspector"]), "--cli", binary, "mcp",
      "--file", file, "--offer", resolve("examples/observations-offer.json"),
      "--method", ...(tool ? ["tools/call", "--tool-name", tool] : ["tools/list"])];
    const result = spawnSync(process.execPath, args, { encoding: "utf8", timeout: 30000 });
    check(result.status === expected && !result.signal && !result.error);
    const reply = JSON.parse(result.stdout);
    if (!tool) return reply.tools.map(t => t.name).sort();
    check(reply.isError === (expected !== 0));
    return expected ? reply.content[0].text : JSON.parse(reply.content[0].text);
  }
  check(run().join(",") === "dmt_draft,dmt_profile,dmt_verify");
  check(run("dmt_profile").score === 89);
  check(run("dmt_verify").matches === true);
  // Inspector 2.21.0 reports tool-level errors with status 5.
  check(run("dmt_draft", 5) === "No metadata configured");
  sample[0] ^= 32; // change exactly one ASCII letter's case
  writeFileSync(file, sample);
  const changed = run("dmt_verify");
  check(changed.matches === false && changed.reason === "fingerprint");
  console.log(`${version.stdout.trim()}, Inspector ${pkg.version}, Node ${process.version}: discovery, score 89, match, missing metadata and changed fingerprint passed.`);
} catch {
  console.error(`Inspector check failed at ${stage}. Check the build and pinned install.`);
  process.exitCode = 1;
} finally {
  rmSync(folder, { recursive: true, force: true });
}
