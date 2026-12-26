// Run from the repository root after cargo build. Uses local Chrome and playwright-core.
const { chromium } = require("playwright-core");
const { execFileSync } = require("node:child_process");
const { mkdirSync } = require("node:fs");
const binary = "target/debug/dmt-cli" + (process.platform === "win32" ? ".exe" : "");
const output = (program, args) => execFileSync(program, args, {
  encoding: "utf8", env: { ...process.env, DMT_DEMO: "1" },
}).trim();
const cli = args => output(binary, args.split(" "));
const file = "examples/observations.csv";
const offer = "examples/observations-offer.json";
const demo = JSON.parse(output(process.execPath, ["tests/mcp.mjs", binary]).split("\n")[0]);
const html = `<!doctype html><style>
*{box-sizing:border-box} body{margin:0;background:#101522;color:#e6eaf6;font:18px/1.62 'Cascadia Mono',Consolas,monospace}
header{display:flex;align-items:center;gap:12px;background:#1b2437;padding:17px 30px;font:600 16px system-ui}
b{color:#b5adff}small{font:14px system-ui;color:#aebbd5;margin-left:auto}
main{padding:26px 32px 34px}pre{font:inherit;margin:0;white-space:pre-wrap;overflow-wrap:anywhere}
.cmd{color:#87e6d2;margin-top:18px}.cmd:first-child{margin-top:0}.ok{color:#92eda4}
.key{color:#b5adff;display:inline-block;width:205px}hr{border:0;border-top:1px solid #303b57;margin:20px 0}
</style><header><b>IPTO</b> / <span></span><small></small></header><main></main>`;

(async () => {
  const browser = await chromium.launch({channel:process.env.BROWSER_CHANNEL || "chrome"});
  try {
    mkdirSync("docs/images", {recursive:true});
    const page = await browser.newPage({viewport:{width:990,height:100},deviceScaleFactor:1.5});
    const capture = async (name,title,lines) => {
      await page.setContent(html);
      await page.evaluate(({title,version,lines}) => {
        document.querySelector("header span").textContent = title;
        document.querySelector("small").textContent = version;
        for (const [type,text,label] of lines) {
          const row = document.createElement(type === "hr" ? "hr" : "pre");
          row.className = type;
          if(label) {
            const key = document.createElement("span");
            key.className = "key";
            key.textContent = label;
            row.append(key);
          }
          row.append(String(text ?? ""));
          document.querySelector("main").append(row);
        }
      }, {title,version:cli("--version"),lines});
      await page.screenshot({path:`docs/images/${name}.png`,fullPage:true});
    };
    const lines = [];
    for(const args of [`profile ${file}`,`validate ${offer}`,`verify ${offer} ${file}`]){
      lines.push(["cmd",`$ dmt-cli ${args}`],[args.startsWith("verify")?"ok":"",cli(args)]);
    }
    await capture("terminal","DMT CLI   /   Desktop offer verification",lines);
    const p = demo.profile;
    await capture("mcp","DMT   /   MCP session inspector",[
      ["ok",`stdio   ·   ${demo.protocol}`,"initialize"],
      ["",demo.tools.join("    "),"tools/list"],["hr"],
      ["cmd","tools/call   →   dmt_profile  {}"],
      ["",`${p.bytes} bytes   ·   ${p.count} records   ·   ${p.columns} columns`,"Snapshot"],
      ["",`${p.score} / 100`,"Quality score"],
      ["",`${p.missing} missing   ·   ${p.duplicates} duplicate   ·   ${p.irregular} irregular`,"Structure"],
      ["hr"],["cmd","tools/call   →   dmt_verify  {}"],["ok",JSON.stringify(demo.verification)]
    ]);
  } finally { await browser.close(); }
})().catch(error=>{console.error(error);process.exitCode=1});
