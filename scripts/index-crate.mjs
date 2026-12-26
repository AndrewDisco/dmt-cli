// Run against a verified release download. Keep existing version records immutable.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const releaseDir = process.argv[2];
const [pkg] = JSON.parse(execFileSync("cargo", [
  "metadata", "--locked", "--no-deps", "--format-version", "1",
])).packages;
const file = `${pkg.name}-${pkg.version}.crate`;
const cksum = createHash("sha256").update(readFileSync(join(releaseDir, file))).digest("hex");
if (!readFileSync(join(releaseDir, "SHA256SUMS"), "utf8").split(/\r?\n/).includes(`${cksum}  ${file}`))
  throw Error("Release checksum mismatch");
const deps = pkg.dependencies.map(d => {
  if (d.rename || d.path || d.registry || d.source !== "registry+https://github.com/rust-lang/crates.io-index")
    throw Error(`Review source for ${d.name} before indexing`);
  return {
    name:d.name, req:d.req, features:d.features, optional:d.optional,
    default_features:d.uses_default_features, target:d.target, kind:d.kind ?? "normal",
    registry:"https://github.com/rust-lang/crates.io-index",
  };
});
const entry = { name:pkg.name, vers:pkg.version, deps, cksum, features:pkg.features, yanked:false };
const dir = "registry/dm/t-";
mkdirSync(dir, {recursive:true});
const dest = join(dir, pkg.name);
const previous = existsSync(dest) ? readFileSync(dest,"utf8") : "";
if (previous.split(/\r?\n/).some(line=>line && JSON.parse(line).vers===pkg.version))
  throw Error("Already indexed");
writeFileSync(dest, previous + JSON.stringify(entry) + "\n");
