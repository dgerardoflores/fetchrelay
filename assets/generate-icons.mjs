// Regenerate the committed desktop and website icons from the canonical SVG.
// Run from the repository root after npm ci.
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const output = mkdtempSync(join(tmpdir(), 'fetchrelay-icons-'));
try {
  execFileSync(process.platform === 'win32' ? 'npx.cmd' : 'npx',
    ['--no-install', 'tauri', 'icon', 'public/fetchrelay-logo.svg', '--output', output],
    { cwd: root, stdio: 'inherit', shell: process.platform === 'win32' });
  const copies = {
    'icon.png': ['public/fetchrelay-web-icon.png', 'src-tauri/icons/fetchrelay-icon.png'],
    'icon.ico': ['public/fetchrelay-icon.ico', 'src-tauri/icons/fetchrelay-icon.ico'],
    'icon.icns': ['src-tauri/icons/fetchrelay-icon.icns'],
    '32x32.png': ['src-tauri/icons/fetchrelay-32x32.png'],
    '128x128.png': ['src-tauri/icons/fetchrelay-128x128.png'],
    '128x128@2x.png': ['src-tauri/icons/fetchrelay-128x128@2x.png']
  };
  for (const [source, targets] of Object.entries(copies)) {
    for (const target of targets) copyFileSync(join(output, source), join(root, target));
  }
  const large = join(output, 'large');
  mkdirSync(large);
  execFileSync(process.platform === 'win32' ? 'npx.cmd' : 'npx',
    ['--no-install', 'tauri', 'icon', 'public/fetchrelay-logo.svg', '--output', large, '--png', '1024'],
    { cwd: root, stdio: 'inherit', shell: process.platform === 'win32' });
  copyFileSync(join(large, '1024x1024.png'), join(root, 'public/fetchrelay-icon.png'));
  copyFileSync(join(root, 'public/fetchrelay-logo.svg'), join(root, 'docs/fetchrelay-logo.svg'));
} finally {
  rmSync(output, { recursive: true, force: true });
}
