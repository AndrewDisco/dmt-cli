import { copyFileSync, mkdirSync, writeFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { arch, platform } from "node:process";

const version = process.argv[2];
if (!/^\d+\.\d+\.\d+(-[\w.-]+)?$/.test(version)) throw Error("Expected a version");
const exe = platform === "win32" ? "dmt-cli.exe" : "dmt-cli";
const name = `@ipto-ai/dmt-cli-${platform}-${arch}`;
mkdirSync("npm-bundle");
copyFileSync(`target/release/${exe}`, `npm-bundle/${exe}`);
for (const doc of ["README.md", "LICENSE", "skills/dmt-cli/SKILL.md"])
  copyFileSync(doc, `npm-bundle/${doc.split("/").at(-1)}`);
writeFileSync("npm-bundle/package.json", JSON.stringify({
  name, version, description: "Check data quality, prepare offers and verify deliveries locally with your AI assistant.", license: "MIT",
  os: [platform], cpu: [arch], repository: "github:ipto-ai/dmt-cli",
  bin: { "dmt-cli": "run.cjs" }
}, null, 2));
writeFileSync("npm-bundle/run.cjs", `#!/usr/bin/env node
const {spawnSync} = require("node:child_process");
const child = spawnSync(require("node:path").join(__dirname, "${exe}"), process.argv.slice(2), {stdio:"inherit"});
if (child.error) throw child.error;
process.exitCode = child.status ?? 2;
`, {mode:0o755});
const npm = args => execFileSync("npm", args, {shell: platform === "win32", stdio:"inherit"});
npm(["pack", "./npm-bundle", "--pack-destination", "out"]);
npm(["install","--ignore-scripts","--prefix","smoke",`./out/ipto-ai-dmt-cli-${platform}-${arch}-${version}.tgz`]);
execFileSync("node", [`smoke/node_modules/${name}/run.cjs`, "verify", "examples/observations-offer.json", "examples/observations.csv"], {stdio:"inherit"});
