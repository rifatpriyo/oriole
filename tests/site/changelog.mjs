// Run with: node --test "tests/site/*.mjs"
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { anchor, inline, releases, shared, toHtml } from '../../scripts/site-changelog-lib.mjs';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');

test('version anchors are the ones the README links to', () => {
  assert.equal(anchor('v0.5.4'), 'v054');
  const ids = releases(read('CHANGELOG.md')).map((entry) => entry.id);
  const wanted = [...read('README.md').matchAll(/CHANGELOG\.md#([\w-]+)/g)].map(([, id]) => id);
  assert.ok(wanted.length > 5);
  for (const id of wanted) assert.ok(ids.includes(id), id);
});

test('HTML in the file is escaped, also inside code and links', () => {
  assert.equal(toHtml('Hi <script>alert(1)</script>'), '<p>Hi &lt;script&gt;alert(1)&lt;/script&gt;</p>');
  assert.equal(inline('`<b>` & "x"'), '<code>&lt;b&gt;</code> &amp; &quot;x&quot;');
  assert.equal(inline('[a"b](https://example.com/?a=1&b="2)'), '<a href="https://example.com/?a=1&amp;b=&quot;2" rel="noopener">a&quot;b</a>');
  assert.equal(inline('[bad](javascript:alert)'), 'bad');
});

test('bold, italic, code and links', () => {
  assert.equal(inline('**Bold `a*b` here** and *this*'), '<strong>Bold <code>a*b</code> here</strong> and <em>this</em>');
  assert.equal(inline('A leading `*` (unread) or `!`'), 'A leading <code>*</code> (unread) or <code>!</code>');
  assert.equal(inline('See [v0.5.3](#v053)'), 'See <a href="#v053">v0.5.3</a>');
  assert.equal(inline('[the docs](docs/DESIGN.md)'), '<a href="https://github.com/rifatpriyo/oriole/blob/main/docs/DESIGN.md" rel="noopener">the docs</a>');
});

test('a table, with an escaped pipe in a cell', () => {
  assert.equal(
    toHtml('| Where | What |\n| --- | --- |\n| **Discord** | `(2) Discord \\| Friends` |'),
    '<table>\n<thead><tr><th scope="col">Where</th><th scope="col">What</th></tr></thead>\n<tbody>\n<tr><td><strong>Discord</strong></td><td><code>(2) Discord | Friends</code></td></tr>\n</tbody>\n</table>',
  );
});

test('lists, one inside another', () => {
  assert.equal(toHtml('- One\n  - Inner\n- Two'), '<ul>\n<li>One\n<ul>\n<li>Inner</li>\n</ul>\n</li>\n<li>Two</li>\n</ul>');
  assert.equal(toHtml('1. First\n2. Second'), '<ol>\n<li>First</li>\n<li>Second</li>\n</ol>');
});

test('headings, quotes and lines', () => {
  assert.equal(toHtml('## v0.5.4\n\n### Added\n\n---'), '<h2 id="v054">v0.5.4</h2>\n<h3>Added</h3>\n<hr>');
  assert.equal(toHtml('> [!IMPORTANT]\n> Read this.'), '<blockquote>\n<p><strong>Important</strong></p>\n<p>Read this.</p>\n</blockquote>');
});

test('releases keep their date and summary, and leave out what is unreleased', () => {
  const text = '# Changelog\n\nIntro\n\n## Unreleased\n\n- Soon\n\n---\n\n## v1.2.0\n\n**2026-01-02** · Better.\n\n- A\n\n---\n\n## v1.1.0\n\nNo date here\n';
  assert.deepEqual(releases(text), [
    { version: 'v1.2.0', id: 'v120', date: '2026-01-02', summary: 'Better.', body: '- A' },
    { version: 'v1.1.0', id: 'v110', date: undefined, summary: '', body: 'No date here' },
  ]);
});

test('the main page has every part the changelog page takes from it', () => {
  for (const name of ['head', 'image', 'nav', 'footer']) assert.ok(shared(read('site/index.html'), name).trim(), name);
});
