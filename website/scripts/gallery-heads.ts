// Writes the gallery's web build into the Pages site as a page per address,
// each with a head of its own: the gallery's entry (`index.html`, which
// `nsh package` titles with the app's name and nothing else) at `<id>.html`
// for every page, `404.html`, and the home page's demos at `embed/<name>.html`.
//
// A page's head is what a link to it shows before any script runs (search
// engines, chat and social previews), so it is written here, at build time,
// with the same tags as the home page's (`src/layouts/Base.astro`): the title
// "<page> · NSH Longbridge", the component's line from `src/lib/components.ts`
// (else the site's description), the canonical address, the favicon, Open
// Graph and the Twitter card. Once the app runs, its `Head` keeps the title in
// step as the gallery moves between pages (`gallery/ui/shell.tsx`).
//
// Every entry gets `<base href>`, so its relative files resolve from the
// site's root at any depth; the demos also get a transparent page, as the
// website draws behind them.
//
// Usage: bun scripts/gallery-heads.ts <entry.html> <out-dir>
// Env: PUBLIC_SITE_BASE, PUBLIC_SITE_URL (read through `astro.config.mjs`).

import { createHash } from 'node:crypto';
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { basename, join } from 'node:path';
import config from '../astro.config.mjs';
import { components } from '../src/lib/components';

const [entryPath, out] = process.argv.slice(2);
if (!entryPath || !out) throw new Error('usage: gallery-heads.ts <entry.html> <out-dir>');

const gallery = join(import.meta.dir, '../../gallery');
// The site's address and base as Astro builds the home page with them.
const site: string = config.site!;
const base: string = config.base!;
// `site.ts` reads Astro's `import.meta.env.BASE_URL` as it loads (Bun's
// `import.meta.env` is the process's environment), so it is given first.
process.env.BASE_URL = base;
const { SITE_DESCRIPTION, SITE_TITLE } = await import('../src/lib/site');

/** Text for an attribute or an element: no markup. */
const esc = (s: string) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

const url = (path: string) => new URL(`${base}${path}`, site).href;

// Every page's label, as the sidebar shows it. `catalog.ts` imports the
// pages (NSH components), so it is read as text: one `{ id: "…", label: "…"`
// per page.
const catalog = readFileSync(join(gallery, 'catalog.ts'), 'utf8');
const labels = new Map([...catalog.matchAll(/\{\s*id:\s*"([^"]+)",\s*label:\s*"([^"]+)"/g)].map((m) => [m[1], m[2]]));
// Each component's line; the pages that are no component's, their own.
const lines = new Map([
  ...components.map((c): [string, string] => [c.id, c.line]),
  ['skill', "The library's skill for coding agents: install it, and see where it goes and what it covers."],
  ['components', 'Every component of the library by what it does, each shown live in the theme you pick.'],
]);

// The gallery's home page is the native app's: on the web the website's
// (Astro) is at the base, so it has no file here.
const ids = readdirSync(join(gallery, 'pages'))
  .filter((f) => f.endsWith('.tsx'))
  .map((f) => basename(f, '.tsx'))
  .filter((id) => id !== 'home');
const unlabeled = ids.filter((id) => !labels.has(id));
if (unlabeled.length) throw new Error(`no label in gallery/catalog.ts for: ${unlabeled.join(', ')}`);

const entry = readFileSync(entryPath, 'utf8');
for (const part of [/<head>/, /<title>[^<]*<\/title>/, /<\/head>/]) {
  if (!part.test(entry)) throw new Error(`no ${part.source} in ${entryPath}`);
}

// The sweep the appearance changes with (`src/lib/gallery-sweep.ts`), one file for every page.
const built = await Bun.build({ entrypoints: [join(import.meta.dir, '../src/lib/gallery-sweep.ts')], minify: true, format: 'iife', target: 'browser' });
if (!built.success) throw new AggregateError(built.logs, 'gallery-sweep.ts does not build');
const sweep = await built.outputs[0].text();
const sweepFile = `gallery-sweep.${createHash('sha256').update(sweep).digest('hex').slice(0, 10)}.js`;
writeFileSync(join(out, sweepFile), sweep);
const sweepTag = `<script defer src="${sweepFile}"></script>`;

/** The entry with `<base href>`, its title replaced, and `tags` and `end` (a style, a script) added to its head. */
function page(title: string, tags: string[] = [], end = '') {
  return entry
    .replace('<head>', () => `<head><base href="${esc(base)}">`)
    .replace(/<title>[^<]*<\/title>/, () => [`<title>${esc(title)}</title>`, ...tags].join('\n'))
    .replace('</head>', () => `${end}</head>`);
}

const favicon = `<link rel="icon" type="image/svg+xml" href="${esc(`${base}favicon.svg`)}">`;

/** The home page's tags (`Base.astro`) for the page at `path`. */
function shareTags(title: string, description: string, path: string) {
  const canonical = esc(url(path));
  const image = esc(url('og-image.png'));
  title = esc(title);
  description = esc(description);
  return [
    `<meta name="description" content="${description}">`,
    `<link rel="canonical" href="${canonical}">`,
    favicon,
    `<meta property="og:type" content="website">`,
    `<meta property="og:site_name" content="${esc(SITE_TITLE)}">`,
    `<meta property="og:title" content="${title}">`,
    `<meta property="og:description" content="${description}">`,
    `<meta property="og:url" content="${canonical}">`,
    `<meta property="og:image" content="${image}">`,
    `<meta property="og:image:width" content="1200">`,
    `<meta property="og:image:height" content="630">`,
    `<meta name="twitter:card" content="summary_large_image">`,
    `<meta name="twitter:title" content="${title}">`,
    `<meta name="twitter:description" content="${description}">`,
    `<meta name="twitter:image" content="${image}">`,
  ];
}

mkdirSync(join(out, 'embed'), { recursive: true });
for (const id of ids) {
  const title = `${labels.get(id)} · ${SITE_TITLE}`;
  writeFileSync(join(out, `${id}.html`), page(title, shareTags(title, lines.get(id) ?? SITE_DESCRIPTION, id), sweepTag));
}
// An address with no page behind it: the gallery sends it to the home page.
writeFileSync(join(out, '404.html'), page(SITE_TITLE, [`<meta name="description" content="${esc(SITE_DESCRIPTION)}">`, favicon], sweepTag));
// The demos are only ever seen in the home page's frames: a title is enough.
const transparent = '<style>:root{color-scheme:light!important}html,body{background:transparent!important}#status{display:none!important}</style>';
for (const name of ['hero', 'tokens', 'sample']) {
  const title = `${name[0].toUpperCase()}${name.slice(1)} demo · ${SITE_TITLE}`;
  writeFileSync(join(out, 'embed', `${name}.html`), page(title, [], transparent));
}
