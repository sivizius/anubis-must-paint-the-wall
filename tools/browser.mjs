// Minimal headless-Chromium driver over the Chrome DevTools Protocol, using
// only Node built-ins (Node 22+ for the global WebSocket).
//
// Pages run with deterministic time: requestAnimationFrame only fires when
// `window.__step(frames)` is called, and Math.random is seeded (default 42).
import { spawn } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";

const deterministicPage = (seed) => `(() => {
  let now = 0;
  let queue = [];
  performance.now = () => now;
  window.requestAnimationFrame = (cb) => queue.push(cb);
  let seed = ${seed};
  Math.random = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  window.__step = (frames = 1) => {
    for (let i = 0; i < frames; i++) {
      now += 1000 / 60;
      const callbacks = queue;
      queue = [];
      callbacks.forEach((cb) => cb(now));
    }
  };
})();`;

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

export async function launchBrowser({
  chromium = process.env.CHROMIUM || "chromium",
  seed = 42
} = {}) {
  const profile = mkdtempSync(path.join(tmpdir(), "anubis-chromium-"));
  const proc = spawn(
    chromium,
    [
      "--headless=new",
      "--remote-debugging-port=0", // Chromium picks a free port: safe when many run at once
      `--user-data-dir=${profile}`,
      "--no-first-run",
      "--disable-gpu",
      // CI runners (Ubuntu 24.04) don't allow the user namespaces Chromium's sandbox needs.
      ...(process.env.CI ? ["--no-sandbox"] : []),
      "about:blank"
    ],
    { stdio: "ignore" }
  );
  proc.on("error", (err) => {
    console.error(`Could not start Chromium (${chromium}): ${err.message}. Set CHROMIUM to its path.`);
    process.exit(1);
  });

  // Chromium writes the port it picked into the profile directory.
  let targets;
  for (let attempt = 0; !targets; attempt++) {
    try {
      const port = readFileSync(path.join(profile, "DevToolsActivePort"), "utf8").split("\n")[0];
      targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
    } catch (err) {
      if (attempt > 100) throw new Error(`Chromium did not start: ${err.message}`);
      await sleep(100);
    }
  }
  const ws = new WebSocket(targets.find((t) => t.type === "page").webSocketDebuggerUrl);
  await new Promise((resolve) => ws.addEventListener("open", resolve, { once: true }));

  let nextId = 1;
  const pending = new Map();
  const eventListeners = new Set();
  ws.addEventListener("message", (event) => {
    const msg = JSON.parse(event.data);
    if (msg.id && pending.has(msg.id)) {
      const { resolve, reject } = pending.get(msg.id);
      pending.delete(msg.id);
      if (msg.error) reject(new Error(`${msg.error.message} (${msg.error.code})`));
      else resolve(msg.result);
    } else if (msg.method) {
      for (const listener of eventListeners) listener(msg);
    }
  });

  const send = (method, params = {}) =>
    new Promise((resolve, reject) => {
      const id = nextId++;
      pending.set(id, { resolve, reject });
      ws.send(JSON.stringify({ id, method, params }));
    });

  const errors = [];
  eventListeners.add((msg) => {
    if (msg.method === "Runtime.exceptionThrown") errors.push(msg.params.exceptionDetails.exception?.description);
  });

  await send("Page.enable");
  await send("Runtime.enable");
  await send("Page.addScriptToEvaluateOnNewDocument", { source: deterministicPage(seed) });

  return {
    send,
    errors,
    async evaluate(expression) {
      const result = await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
      if (result.exceptionDetails) throw new Error(result.exceptionDetails.exception?.description ?? "evaluation failed");
      return result.result.value;
    },
    async open(url, { width = 800, height = 450, deviceScaleFactor = 1, mobile = false } = {}) {
      await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor, mobile });
      const loaded = new Promise((resolve) => {
        const listener = (msg) => {
          if (msg.method !== "Page.loadEventFired") return;
          eventListeners.delete(listener);
          resolve();
        };
        eventListeners.add(listener);
      });
      await send("Page.navigate", { url });
      await loaded;
    },
    async close() {
      ws.close();
      const exited = new Promise((resolve) => proc.once("exit", resolve));
      proc.kill();
      await exited;
      rmSync(profile, { recursive: true, force: true, maxRetries: 5 });
    }
  };
}
