// Finding text in a service's page on macOS. WebKit's own find for apps neither
// counts matches nor marks all of them. This runs apart from the page's
// scripts, in a world of its own, and marks matches with CSS highlights, so
// nothing is added to the page.
if (!globalThis.orioleFind) {
  const MARKS = 'oriole-find';
  const ACTIVE = 'oriole-find-active';
  const LIMIT = 20000;
  const SKIPPED = new Set(['SCRIPT', 'STYLE', 'NOSCRIPT', 'TEMPLATE', 'TEXTAREA', 'SELECT', 'IFRAME', 'OBJECT']);
  const WORD = /[\p{L}\p{M}\p{N}_]/u;

  let query = null;
  let matches = [];
  let active = -1;
  let observer = null;
  let timer = 0;
  const styled = new WeakSet();

  const style = (root) => {
    if (styled.has(root)) return;
    styled.add(root);
    const view = (root.ownerDocument ?? root).defaultView;
    const sheet = new view.CSSStyleSheet();
    sheet.replaceSync(
      `::highlight(${MARKS}) { background-color: #ffe066; color: #1a1710; }` +
        `::highlight(${ACTIVE}) { background-color: #f08a24; color: #1a1710; }`,
    );
    root.adoptedStyleSheets = [...root.adoptedStyleSheets, sheet];
  };

  // Same length as the text, so that positions stay true.
  const fold = (text) => {
    const spaced = text.replace(/\s/g, ' ');
    if (query.matchCase) return spaced;
    const lower = spaced.toLowerCase();
    if (lower.length === spaced.length) return lower;
    return Array.from(spaced, (char) => {
      const small = char.toLowerCase();
      return small.length === char.length ? small : char;
    }).join('');
  };

  // Pieces of text that a reader sees as one, each with the nodes it is made of.
  const runs = function* (root) {
    let nodes = [];
    let text = '';
    const flush = () => {
      const run = text.length >= query.term.length ? { nodes, text } : null;
      nodes = [];
      text = '';
      return run;
    };
    const inner = [];
    const walk = function* (parent) {
      for (let node = parent.firstChild; node; node = node.nextSibling) {
        if (node.nodeType === Node.TEXT_NODE) {
          if (node.data) {
            nodes.push({ node, start: text.length });
            text += node.data;
          }
          continue;
        }
        if (node.nodeType !== Node.ELEMENT_NODE) continue;
        if (node.tagName === 'IFRAME') {
          try {
            if (node.contentDocument?.body && node.getClientRects().length) inner.push(node.contentDocument);
          } catch {
            // Another site's frame stays closed.
          }
        }
        if (SKIPPED.has(node.tagName)) continue;
        const { display, visibility } = node.ownerDocument.defaultView.getComputedStyle(node);
        if (display === 'none') continue;
        const inline = display.startsWith('inline') && display !== 'inline-block' && display !== 'inline-flex';
        const apart = (!inline && display !== 'contents') || node.tagName === 'BR';
        if (apart) {
          const run = flush();
          if (run) yield run;
        }
        if (node.shadowRoot) {
          style(node.shadowRoot);
          yield* walk(node.shadowRoot);
        }
        if (visibility !== 'hidden' || node.childElementCount) yield* walk(node);
        if (apart) {
          const run = flush();
          if (run) yield run;
        }
      }
    };
    style(root);
    yield* walk(root.body);
    const last = flush();
    if (last) yield last;
    for (const document of inner) yield* runs(document);
  };

  const locate = (nodes, offset, end) => {
    let low = 0;
    let high = nodes.length - 1;
    while (low < high) {
      const middle = (low + high + 1) >> 1;
      if (nodes[middle].start < offset || (!end && nodes[middle].start === offset)) low = middle;
      else high = middle - 1;
    }
    return [nodes[low].node, offset - nodes[low].start];
  };

  const visible = (node) => {
    const view = node.ownerDocument.defaultView;
    return view.getComputedStyle(node.parentElement ?? node.parentNode.host).visibility !== 'hidden';
  };

  const search = () => {
    const found = [];
    const needle = query.needle;
    for (const { nodes, text } of runs(document)) {
      const folded = fold(text);
      for (let at = folded.indexOf(needle); at >= 0 && found.length < LIMIT; ) {
        const stop = at + needle.length;
        const apart =
          !query.wholeWord ||
          (!(at > 0 && WORD.test(folded[at - 1])) && !(stop < folded.length && WORD.test(folded[stop])));
        if (apart) {
          const [startNode, startOffset] = locate(nodes, at, false);
          const [endNode, endOffset] = locate(nodes, stop, true);
          if (visible(startNode)) {
            const range = startNode.ownerDocument.createRange();
            range.setStart(startNode, startOffset);
            range.setEnd(endNode, endOffset);
            if (range.getClientRects().length) found.push(range);
          }
        }
        at = folded.indexOf(needle, apart ? stop : at + 1);
      }
    }
    return found;
  };

  const registries = () => {
    const all = new Set([CSS.highlights]);
    for (const range of matches) {
      const view = range.startContainer.ownerDocument.defaultView;
      if (view) all.add(view.CSS.highlights);
    }
    return all;
  };

  const unmark = () => {
    for (const registry of registries()) {
      registry.delete(MARKS);
      registry.delete(ACTIVE);
    }
  };

  const mark = () => {
    const byView = new Map();
    matches.forEach((range, index) => {
      const view = range.startContainer.ownerDocument.defaultView;
      if (!view) return;
      if (!byView.has(view)) byView.set(view, { marks: [], active: [] });
      byView.get(view)[index === active ? 'active' : 'marks'].push(range);
    });
    for (const [view, ranges] of byView) {
      for (const [name, list, priority] of [[MARKS, ranges.marks, 0], [ACTIVE, ranges.active, 1]]) {
        const highlight = new view.Highlight();
        for (const range of list) highlight.add(range);
        highlight.priority = priority;
        view.CSS.highlights.set(name, highlight);
      }
    }
  };

  const report = () => {
    window.webkit.messageHandlers.orioleFind.postMessage({
      request: query.request,
      matches: matches.length,
      active: active + 1,
    });
  };

  // Brings a match into view inside every area that scrolls, and only then.
  const reveal = (range) => {
    let element = range.startContainer.parentElement ?? range.startContainer.parentNode.host;
    while (element) {
      const owner = element.ownerDocument;
      const view = owner.defaultView;
      const page = element === owner.scrollingElement;
      const { overflowX, overflowY } = view.getComputedStyle(element);
      const scrolls = (overflow, size, shown) => size > shown && (page || /auto|scroll|overlay/.test(overflow));
      const box = page
        ? { top: 0, left: 0, bottom: view.innerHeight, right: view.innerWidth }
        : element.getBoundingClientRect();
      const rect = range.getBoundingClientRect();
      if (scrolls(overflowY, element.scrollHeight, element.clientHeight) && (rect.top < box.top || rect.bottom > box.bottom)) {
        element.scrollTop += (rect.top + rect.bottom - box.top - box.bottom) / 2;
      }
      if (scrolls(overflowX, element.scrollWidth, element.clientWidth) && (rect.left < box.left || rect.right > box.right)) {
        element.scrollLeft += (rect.left + rect.right - box.left - box.right) / 2;
      }
      const root = element.getRootNode();
      element = element.parentElement ?? root.host ?? (root === element ? null : view.frameElement);
    }
  };

  const same = (a, b) =>
    a && b && a.startContainer === b.startContainer && a.startOffset === b.startOffset;

  // The page changed under the search: new messages, or older ones scrolled in.
  const refresh = () => {
    timer = 0;
    if (!query) return;
    const before = matches[active];
    const count = matches.length;
    unmark();
    matches = search();
    const kept = before ? matches.findIndex((range) => same(range, before)) : -1;
    const old = active;
    active = kept >= 0 ? kept : Math.min(Math.max(active, 0), matches.length - 1);
    mark();
    if (count !== matches.length || old !== active) report();
  };

  const stop = () => {
    observer?.disconnect();
    observer = null;
    clearTimeout(timer);
    timer = 0;
    unmark();
    matches = [];
    active = -1;
    query = null;
  };

  globalThis.orioleFind = {
    start(term, matchCase, wholeWord, request) {
      if (typeof Highlight !== 'function' || !CSS.highlights) return false;
      stop();
      query = { term, matchCase, wholeWord, request };
      query.needle = fold(term);
      matches = search();
      // Starts with what is on screen, as a browser does.
      active = matches.findIndex((range) => {
        const { top, bottom } = range.getBoundingClientRect();
        return top >= 0 && bottom <= innerHeight;
      });
      if (active < 0 && matches.length) active = 0;
      mark();
      if (active >= 0) reveal(matches[active]);
      observer = new MutationObserver(() => {
        timer ||= setTimeout(refresh, 400);
      });
      observer.observe(document, { subtree: true, childList: true, characterData: true });
      report();
      return true;
    },
    step(forward) {
      if (!query || !matches.length) return;
      active = (active + (forward ? 1 : -1) + matches.length) % matches.length;
      mark();
      reveal(matches[active]);
      report();
    },
    stop,
  };
}
