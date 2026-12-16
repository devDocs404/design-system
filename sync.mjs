#!/usr/bin/env node
// Syncs generated design-system outputs into each configured project repo.
// Modes:
//   --dry-run (default) : prints planned file copies without modifying target repos
//   --write             : copies generated files into each target repo
//   --check             : exits 1 if any target file is missing or differs from source

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.dirname(fileURLToPath(import.meta.url));
const CONFIG_PATH = path.join(ROOT, 'sync.config.json');

const args = new Set(process.argv.slice(2));
const mode = args.has('--write') ? 'write' : args.has('--check') ? 'check' : 'dry-run';

const config = JSON.parse(fs.readFileSync(CONFIG_PATH, 'utf8'));

function expandTarget(t) {
  const out = [];
  if (t.include) {
    for (const rel of t.include) {
      out.push({
        from: path.resolve(ROOT, t.source, rel),
        to: path.resolve(ROOT, t.dest, rel),
      });
    }
  }
  if (t.copies) {
    for (const c of t.copies) {
      out.push({
        from: path.resolve(ROOT, c.from),
        to: path.resolve(ROOT, c.to),
      });
    }
  }
  return out;
}

let staleCount = 0;

for (const target of config.targets) {
  const projectRoot = path.resolve(ROOT, '..', target.name);
  const exists = fs.existsSync(projectRoot);
  console.log(`\n[${target.name}] (${target.kind}) root=${projectRoot} exists=${exists}`);

  for (const { from, to } of expandTarget(target)) {
    if (!fs.existsSync(from)) {
      console.error(`  ERROR missing source: ${from}`);
      process.exit(1);
    }

    const srcBuf = fs.readFileSync(from);
    const dstExists = fs.existsSync(to);
    const matches = dstExists && Buffer.compare(srcBuf, fs.readFileSync(to)) === 0;
    const status = !dstExists ? 'NEW' : matches ? 'OK' : 'STALE';

    if (mode === 'dry-run') {
      console.log(`  ${status.padEnd(5)} ${path.relative(ROOT, from)} -> ${to}`);
    } else if (mode === 'check') {
      console.log(`  ${status.padEnd(5)} ${to}`);
      if (status !== 'OK') staleCount++;
    } else if (mode === 'write') {
      if (status === 'OK') {
        console.log(`  OK    ${to}`);
      } else {
        fs.mkdirSync(path.dirname(to), { recursive: true });
        fs.copyFileSync(from, to);
        console.log(`  WRITE ${to}`);
      }
    }
  }
}

if (mode === 'check' && staleCount > 0) {
  console.error(`\n${staleCount} target file(s) are missing or out of date. Run: node sync.mjs --write`);
  process.exit(1);
}
