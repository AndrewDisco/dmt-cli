import { spawn, execFileSync } from "node:child_process";
import { createInterface } from "node:readline";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const offer = JSON.parse(readFileSync("examples/observations-offer.json"));
for (const configured of [true, false]) {
  const args = ["mcp-config", "--file", "examples/observations.csv"];
  if (configured) args.push("--offer", "examples/observations-offer.json", "--metadata", "examples/metadata.json");
  const binary = process.argv[2] ?? "target/debug/dmt-cli";
  assert.equal(execFileSync(binary, ["skill"], {encoding:"utf8"}).replaceAll("\r\n","\n"),
    readFileSync("skills/dmt-cli/SKILL.md","utf8").replaceAll("\r\n","\n"));
  const config = JSON.parse(execFileSync(binary,args)).mcpServers["ipto-dmt"];
  const proc = spawn(config.command, config.args, { stdio: ["pipe", "pipe", "inherit"] });
  const timer = setTimeout(() => proc.kill(), 15000);
  const lines = createInterface({ input: proc.stdout })[Symbol.asyncIterator]();
  const send = msg => proc.stdin.write(JSON.stringify({ jsonrpc: "2.0", ...msg }) + "\n");
  let id = 0;
  async function request(method, params = {}) {
    send({ id: ++id, method, params });
    const { value } = await lines.next();
    assert.ok(value, "server closed before responding");
    const reply = JSON.parse(value);
    assert.equal(reply.id, id);
    assert.ok(reply.result, JSON.stringify(reply.error));
    return reply.result;
  }
  const call = name => request("tools/call", { name, arguments: {} });
  try {
    const hello = await request("initialize", {
      protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "dmt-test", version: "1" },
    });
    assert.ok(hello.capabilities.tools);
    send({ method: "notifications/initialized" });
    const { tools } = await request("tools/list");
    assert.deepEqual(tools.map(t => t.name).sort(), ["dmt_draft", "dmt_profile", "dmt_verify"]);
    for (const t of tools) assert.deepEqual(Object.keys(t.inputSchema.properties ?? {}), []);
    const profile = (await call("dmt_profile")).content[0].text;
    assert.equal(JSON.parse(profile).hash, offer.hash);
    assert.doesNotMatch(profile, /North|observations|seller|humidity/);
    // An extra path must never select another file, even on permissive SDKs.
    send({ id: ++id, method: "tools/call", params: {
      name: "dmt_profile", arguments: { file: "examples/metadata.json" },
    } });
    const attempt = JSON.parse((await lines.next()).value);
    assert.equal(attempt.id, id);
    if (!attempt.error && !attempt.result.isError)
      assert.equal(attempt.result.content[0].text, profile);
    const checked = await call("dmt_verify");
    const draft = await call("dmt_draft");
    if (process.env.DMT_DEMO && configured) {
      console.log(JSON.stringify({protocol: hello.protocolVersion, tools: tools.map(t => t.name).sort(),
        profile: JSON.parse(profile), verification: JSON.parse(checked.content[0].text)}));
    }
    if (configured) {
      assert.equal(JSON.parse(checked.content[0].text).matches, true);
      assert.deepEqual(JSON.parse(draft.content[0].text), offer);
    } else {
      assert.ok(checked.isError && draft.isError);
    }
  } finally {
    proc.stdin.end();
    clearTimeout(timer);
    proc.kill();
  }
}
console.log("MCP discovery, snapshot, delivery verification, draft and missing permissions passed.");
