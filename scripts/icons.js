// Draws the menu bar glyph and the app icon with Google Chrome. Run: node scripts/icons.js
const { execFileSync } = require('child_process'), fs = require('fs'), os = require('os'), path = require('path');
const CHROME = process.env.CHROME || '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
const out = path.join(__dirname, '../app/assets'), work = fs.mkdtempSync(path.join(os.tmpdir(), 'margin-icons-'));
// A trackpad with its right edge lit. In the menu bar there is a gap around the edge, so it reads without colour.
const menu = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke="#000" stroke-linecap="round"><path d="M15.2 4.4A3.4 3.4 0 0 0 12.85 3.25H5.15A3.4 3.4 0 0 0 1.75 6.65v4.7a3.4 3.4 0 0 0 3.4 3.4h7.7a3.4 3.4 0 0 0 2.35-1.15" stroke-width="1.3"/><path d="M15.7 7v4" stroke-width="2.4"/></svg>`;
const app = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024"><defs>
<linearGradient id="a" x2="0" y2="1"><stop stop-color="#34383f"/><stop offset="1" stop-color="#121418"/></linearGradient>
<linearGradient id="e" x2="0" y2="1"><stop stop-color="#ffd27a"/><stop offset="1" stop-color="#ff6a3d"/></linearGradient>
<radialGradient id="g"><stop stop-color="#ff8a4a" stop-opacity=".68"/><stop offset="1" stop-color="#ff8a4a" stop-opacity="0"/></radialGradient>
<clipPath id="c"><rect x="100" y="100" width="824" height="824" rx="186"/></clipPath></defs>
<g clip-path="url(#c)"><rect x="100" y="100" width="824" height="824" fill="url(#a)"/><ellipse cx="780" cy="512" rx="250" ry="350" fill="url(#g)"/></g>
<rect x="222" y="296" width="568" height="432" rx="96" fill="#1b1e23" stroke="#9aa2ad" stroke-width="28"/>
<rect x="744" y="364" width="80" height="296" rx="40" fill="url(#e)"/>
<rect x="103" y="103" width="818" height="818" rx="183" fill="none" stroke="#fff" stroke-opacity=".2" stroke-width="6"/></svg>`;
// Drawn once, large, and scaled down by macOS: Chrome will not make a window as small as an icon.
const draw = (svg, name) => {
  const page = path.join(work, `${name}.html`), big = path.join(work, `${name}.png`);
  fs.writeFileSync(page, `<!doctype html><style>*{margin:0}svg{display:block;width:1024px;height:1024px}</style>${svg}`);
  execFileSync(CHROME, ['--headless', '--disable-gpu', '--no-first-run', `--user-data-dir=${path.join(work, 'chrome')}`, '--force-device-scale-factor=1', '--window-size=1024,1024', '--hide-scrollbars', '--default-background-color=00000000', `--screenshot=${big}`, `file://${encodeURI(page)}`], { stdio: 'ignore', timeout: 30000 });
  return (n, to = path.join(work, `${name}-${n}.png`)) => { execFileSync('/usr/bin/sips', ['-z', n, n, big, '--out', to], { stdio: 'ignore' }); return fs.readFileSync(to); };
};
try {
  draw(menu, 'menu')(54, path.join(out, 'menu.png'));
  const size = draw(app, 'app');
  // .icns is a header and a list of tagged PNGs.
  const parts = [];
  for (const [tag, n] of [['ic11', 32], ['ic12', 64], ['ic07', 128], ['ic08', 256], ['ic09', 512], ['ic10', 1024]]) {
    const png = size(n), head = Buffer.alloc(8); head.write(tag); head.writeUInt32BE(png.length + 8, 4); parts.push(head, png);
  }
  const body = Buffer.concat(parts), head = Buffer.alloc(8); head.write('icns'); head.writeUInt32BE(body.length + 8, 4);
  fs.writeFileSync(path.join(out, 'Margin.icns'), Buffer.concat([head, body]));
  size(256, path.join(out, 'icon.png'));
} finally { fs.rmSync(work, { recursive: true, force: true }); }
