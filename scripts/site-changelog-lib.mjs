// Turns the Markdown that CHANGELOG.md uses into HTML for the website: headings,
// paragraphs, bold, italic, inline code, links, lists, tables, quotes and lines.
// Anything else comes out as plain text, and HTML in the file is escaped.

const REPOSITORY = 'https://github.com/rifatpriyo/oriole/blob/main/';

export function escapeHtml(text) {
  return text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
}

/** "v0.5.4" becomes "v054", as GitHub does it, so the README's links work here too. */
export function anchor(heading) {
  return heading.toLowerCase().replace(/[^\p{L}\p{N}\s_-]/gu, '').trim().replace(/\s/g, '-');
}

function link(words, address) {
  if (address.startsWith('#')) return `<a href="${address}">${words}</a>`;
  if (/^https?:\/\//.test(address)) return `<a href="${address}" rel="noopener">${words}</a>`;
  // Any other scheme stays text. A path leads to the file in the repository.
  if (/^[a-z][a-z0-9+.-]*:/i.test(address)) return words;
  return `<a href="${REPOSITORY}${address.replace(/^\.?\//, '')}" rel="noopener">${words}</a>`;
}

/** The words of one line. */
export function inline(text) {
  // Code is set aside first, so nothing inside it is read as Markdown.
  const codes = [];
  const held = text.replace(/`([^`]+)`/g, (_, code) => `\u0000${codes.push(code.replace(/\\\|/g, '|')) - 1}\u0000`);
  return escapeHtml(held)
    .replace(/\\([\\`*_{}[\]()#+.!|-])/g, (_, mark) => `&#${mark.charCodeAt(0)};`)
    .replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, (_, words, address) => link(words, address))
    .replace(/\*\*(.+?)\*\*/g, '<strong>$1</strong>')
    .replace(/\*([^*\s](?:[^*]*[^*\s])?)\*/g, '<em>$1</em>')
    .replace(/\u0000(\d+)\u0000/g, (_, at) => `<code>${escapeHtml(codes[at])}</code>`);
}

const ITEM = /^(\s*)(?:[-*]|\d+\.)\s+(.*)$/;
const RULE = /^---+$/;
const isTable = (lines, at) => lines[at]?.startsWith('|') && /^\|[\s:|-]+\|$/.test(lines[at + 1]?.trim() ?? '');

/** The cells of a table row. A pipe written as \| belongs to its cell. */
function cells(line) {
  return line.trim().replace(/^\||\|$/g, '').split(/(?<!\\)\|/).map((cell) => cell.trim());
}

function table(rows) {
  const [head, , ...body] = rows.map(cells);
  const line = (row, tag) => `<tr>${row.map((cell) => `<${tag}${tag === 'th' ? ' scope="col"' : ''}>${inline(cell)}</${tag}>`).join('')}</tr>`;
  return `<table>\n<thead>${line(head, 'th')}</thead>\n<tbody>\n${body.map((row) => line(row, 'td')).join('\n')}\n</tbody>\n</table>`;
}

function list(lines) {
  const tag = /^\s*\d+\./.test(lines[0]) ? 'ol' : 'ul';
  const depth = lines[0].match(ITEM)[1].length;
  const items = [];
  for (const line of lines) {
    const item = line.match(ITEM);
    if (item && item[1].length <= depth) items.push({ words: item[2], inner: [] });
    else if (item || items.at(-1).inner.length) items.at(-1).inner.push(line);
    else if (line.trim()) items.at(-1).words += ` ${line.trim()}`;
  }
  return `<${tag}>\n${items.map(({ words, inner }) => `<li>${inline(words)}${inner.length ? `\n${list(inner)}\n` : ''}</li>`).join('\n')}\n</${tag}>`;
}

function quote(lines) {
  const words = lines.map((line) => line.replace(/^>\s?/, ''));
  // GitHub's callouts: > [!IMPORTANT]
  const kind = words[0].match(/^\[!(\w+)\]$/)?.[1].toLowerCase();
  if (!kind) return `<blockquote>\n${toHtml(words.join('\n'))}\n</blockquote>`;
  return `<blockquote>\n<p><strong>${kind[0].toUpperCase()}${kind.slice(1)}</strong></p>\n${toHtml(words.slice(1).join('\n'))}\n</blockquote>`;
}

/** Markdown to HTML. */
export function toHtml(markdown) {
  const lines = markdown.split(/\r?\n/);
  const out = [];
  let at = 0;
  const take = (keep) => {
    const start = at;
    while (at < lines.length && keep(lines[at])) at += 1;
    return lines.slice(start, at);
  };
  while (at < lines.length) {
    const line = lines[at];
    const heading = line.match(/^(#{1,6})\s+(.*)$/);
    if (!line.trim()) at += 1;
    else if (heading) {
      // Only versions get an anchor. "Tests" and the like come back in each one.
      const id = heading[1].length === 2 ? ` id="${anchor(heading[2])}"` : '';
      out.push(`<h${heading[1].length}${id}>${inline(heading[2])}</h${heading[1].length}>`);
      at += 1;
    } else if (RULE.test(line)) {
      out.push('<hr>');
      at += 1;
    } else if (isTable(lines, at)) out.push(table(take((one) => one.startsWith('|'))));
    else if (line.startsWith('>')) out.push(quote(take((one) => one.startsWith('>'))));
    else if (ITEM.test(line)) out.push(list(take((one) => ITEM.test(one) || /^\s+\S/.test(one))));
    else {
      const start = at;
      const words = take((one) => one.trim() && !/^(#{1,6}\s|>|\|)/.test(one) && !ITEM.test(one) && !RULE.test(one));
      // A line that only looks like something else is still words.
      if (at === start) words.push(lines[at++]);
      out.push(`<p>${inline(words.map((one) => one.trim()).join(' '))}</p>`);
    }
  }
  return out.join('\n');
}

/**
 * The released versions, newest first: { version, id, date, summary, body }.
 * What comes before the first one, and anything unreleased, is left out.
 */
export function releases(changelog) {
  return changelog.split(/^(?=## )/m).filter((part) => /^## v\d/.test(part)).map((part) => {
    const [title, ...rest] = part.split(/\r?\n/);
    const version = title.slice(3).trim();
    const body = rest.join('\n').replace(/\n---\s*$/, '').trim();
    const [first] = body.split('\n');
    const [, date, summary] = first.match(/^\*\*(\d{4}-\d{2}-\d{2})\*\*(?:\s*·\s*(.*))?$/) ?? [];
    return { version, id: anchor(version), date, summary: summary ?? '', body: date ? body.slice(first.length).trim() : body };
  });
}

/** The part of a page between <!-- shared:name:start --> and <!-- shared:name:end -->. */
export function shared(page, name) {
  const part = page.match(new RegExp(`<!-- shared:${name}:start -->\\r?\\n([\\s\\S]*?)\\r?\\n *<!-- shared:${name}:end -->`));
  if (!part) throw new Error(`site/index.html has no shared:${name} block.`);
  return part[1];
}
