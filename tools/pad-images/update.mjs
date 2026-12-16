// Scarica da internet le immagini dei controller e le salva in assets/pads/.
//
// Fonti (tutte con licenza libera, vedi CREDITS.md):
//   - e7d/gamepad-viewer (MIT): Xbox One, DualShock 4, DualSense
//   - shmove/gamepadviewer-procon (BSD, Open Joystick Display): Switch Pro
//   - KernelZechs/open-joystick-display (BSD): Joy-Con
//
// Uso (serve Node.js 18+ e Git):
//   cd tools/pad-images
//   npm install
//   npx playwright install chromium
//   node update.mjs
//
// Per aggiungere un pad: aggiungi una voce a JOBS e il modello in src/pad_model.rs.

import { chromium } from "playwright";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const outDir = path.resolve(here, "../../assets/pads");
const MAX_W = 560;
const MAX_H = 400;

const REPOS = {
  e7d: "https://github.com/e7d/gamepad-viewer.git",
  procon: "https://github.com/shmove/gamepadviewer-procon.git",
  ojd: "https://github.com/sidschingis/open-joystick-display.git",
};

// [file di uscita, funzione che restituisce l'HTML da fotografare]
const JOBS = [
  ["xbox_one", (r) => e7d(r, "xbox-one", "black")],
  ["xbox_one_white", (r) => e7d(r, "xbox-one", "white")],
  ["ps4", (r) => e7d(r, "ds4", "black")],
  ["ps4_white", (r) => e7d(r, "ds4", "white")],
  ["ps5", (r) => e7d(r, "dualsense", "white")],
  ["ps5_black", (r) => e7d(r, "dualsense", "black")],
  ["switch_pro", (r) => procon(r)],
  ["joycons", (r) => svg(path.join(r.ojd, "app/themes/ojd-nintendo-switch/images/joycons-gray.svg"))],
];

const STYLE = "html,body{margin:0;background:transparent}#pad{display:inline-block}";

// Template di gamepad-viewer: base + tasti sovrapposti con il loro CSS.
function e7d(r, name, color) {
  const dir = path.join(r.e7d, "templates", name);
  const markup = fs
    .readFileSync(path.join(dir, "template.html"), "utf8")
    .replace(/<link[^>]*>/g, "")
    .replace(/<script[^>]*><\/script>/g, "");
  const css = fs.readFileSync(path.join(dir, "template.css"), "utf8");
  return `<!doctype html><html><head><base href="${pathToFileURL(dir)}/">
<style>${STYLE} #gamepad{position:relative;background-repeat:no-repeat}.clear{clear:both}</style>
<style>${css}</style></head><body>
<div id="pad"><div id="gamepad" data-color="${color}">${markup}</div></div></body></html>`;
}

// Skin "procon" per GamepadViewer.
function procon(r) {
  const css = fs
    .readFileSync(path.join(r.procon, "procon.css"), "utf8")
    .replaceAll("https://shmove.github.io/gamepadviewer-procon/", "");
  const spans = [
    "trigger-button left", "trigger-button right", "bumper left", "bumper right",
    "back", "start", "button a", "button b", "button x", "button y",
    "stick left", "stick right", "face up", "face down", "face left", "face right",
  ].map((c) => `<span class="${c}"></span>`).join("");
  return `<!doctype html><html><head><base href="${pathToFileURL(r.procon)}/">
<style>${STYLE}.controller{position:relative}.controller span{display:block}</style>
<style>${css}</style></head><body>
<div id="pad"><div class="controller custom">${spans}</div></div></body></html>`;
}

function svg(file) {
  return `<!doctype html><html><head><style>${STYLE}img{display:block}</style></head>
<body><div id="pad"><img src="${pathToFileURL(file)}"></div></body></html>`;
}

function clone(url, dest) {
  console.log(`Scarico ${url}`);
  execFileSync("git", ["clone", "--quiet", "--depth", "1", url, dest], { stdio: "inherit" });
}

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "pad-images-"));
try {
  const r = {};
  for (const [key, url] of Object.entries(REPOS)) {
    r[key] = path.join(tmp, key);
    clone(url, r[key]);
  }
  fs.mkdirSync(outDir, { recursive: true });

  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 2000, height: 1500 } });
  for (const [name, make] of JOBS) {
    const file = path.join(tmp, `${name}.html`);
    fs.writeFileSync(file, make(r));
    await page.goto(pathToFileURL(file).href);
    await page.waitForLoadState("networkidle");
    // Ridimensiona per stare in MAX_W x MAX_H.
    await page.evaluate(([mw, mh]) => {
      const el = document.getElementById("pad");
      const b = el.firstElementChild.getBoundingClientRect();
      el.style.zoom = Math.min(1, mw / b.width, mh / b.height);
    }, [MAX_W, MAX_H]);
    const target = page.locator("#pad > *").first();
    await target.screenshot({ path: path.join(outDir, `${name}.png`), omitBackground: true });
    console.log(`  ✔ assets/pads/${name}.png`);
  }
  await browser.close();
  console.log("Fatto. L'immagine 'generic.png' è disegnata a mano e non viene toccata.");
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}
