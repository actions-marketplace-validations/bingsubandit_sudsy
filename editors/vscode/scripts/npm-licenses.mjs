// Usage: node scripts/npm-licenses.mjs [output file]. Writes the license texts of every npm
// package bundled into the extension (the non-dev entries of package-lock.json, read from
// node_modules, so run `npm ci` first) to THIRD-PARTY-LICENSES-NODE.md; the .vsix ships it.
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const out = process.argv[2] ?? join(root, 'THIRD-PARTY-LICENSES-NODE.md');
const lock = JSON.parse(readFileSync(join(root, 'package-lock.json'), 'utf8'));

let text =
  '# Third-party licenses: npm packages\n\nThe extension bundles the packages below (npm), each under the license named with it.\n';
for (const [path, pkg] of Object.entries(lock.packages)) {
  if (!path || pkg.dev) continue;
  const dir = join(root, path);
  const file = readdirSync(dir).find((f) => /^licen[sc]e/i.test(f));
  if (!file) throw new Error(`${path}: no license file`);
  const name = path.replace(/^node_modules\//, '');
  text += `\n## ${name} ${pkg.version} (${pkg.license})\n\n\`\`\`text\n${readFileSync(join(dir, file), 'utf8').trim()}\n\`\`\`\n`;
}
writeFileSync(out, text);
