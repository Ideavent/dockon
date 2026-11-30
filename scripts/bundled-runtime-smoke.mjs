import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { DaemonHarness } from "./lib/daemon-harness.mjs";

const directory = resolve(process.argv[2]);
const harness = new DaemonHarness();
harness.connection = JSON.parse(
  await readFile(join(process.env.DOCKON_DATA_DIR, "connection.json"), "utf8"),
);
const installed = await harness.call("runtime_installed");
const bundled = (name) => {
  const runtime = installed.find(
    (entry) => entry.runtime === name && entry.source === "dockon_bundle",
  );
  assert.ok(runtime, `Missing bundled runtime: ${name}`);
  return runtime;
};
const cgi = bundled("php-cgi");
bundled("caddy");
const catalogNames =
  process.platform === "darwin"
    ? ["apache", "nginx", "php", "php-cgi"]
    : ["apache", "nginx"];
for (const runtime of catalogNames) {
  const { versions } = await harness.call("runtime_catalog", { runtime });
  assert.ok(
    versions.some(
      (entry) =>
        entry.version === bundled(runtime).version &&
        entry.support === "bundled",
    ),
    `Catalog does not list bundled ${runtime}`,
  );
}
const install = await harness.call("runtime_install", {
  runtime: "node",
  version: bundled("node").version,
});
const outcome = await harness.wait(install.id);
assert.equal(outcome.status, "completed", outcome.error);
assert.equal(
  (await harness.call("runtime_installed")).length,
  installed.length,
);

for (const [name, output, fastcgi] of [
  ["node", /dockon · Node\.js/, false],
  ["php", /dockon · PHP/, false],
  ["apache", /dockon · PHP/, true],
  ["nginx", /dockon · PHP/, true],
  ["apache", /Dockon · Apache/, false],
  ["nginx", /Dockon · Nginx/, false],
]) {
  const id = `bundled-${name}${fastcgi ? "-fcgi" : ""}`;
  await harness.call("project_create", {
    id,
    name: id,
    root: join(directory, id),
    runtime_installation: bundled(name).id,
    ...(fastcgi ? { php_cgi_installation: cgi.id } : {}),
  });
  const project = await harness.action("start", id);
  try {
    const response = await fetch(`http://127.0.0.1:${project.port}/`, {
      signal: AbortSignal.timeout(10000),
    });
    assert.equal(response.status, 200, `Bundled ${name} HTTP response`);
    assert.match(await response.text(), output);
  } finally {
    await harness.action("stop", id);
  }
}
console.log(
  "PASS bundled versions, idempotent installation and native Node, PHP, Apache and Nginx HTTP",
);
