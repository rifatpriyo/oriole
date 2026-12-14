// 23:00, the memory section. The visitor picks the apps they keep open and what
// each service does in oriole, and everything else follows: two drawn Task
// Managers, two bars and the number. The figures are the JSON block in
// index.html, and the sums are in memory-model.js.
import { reduced, setUpRadios, whenNear } from './demos/stage.js';
import { basisOf, compare, formatMb, shareOf } from './memory-model.js';
import { dateLabel } from './release.js';
import { whenSeen } from './reveal.js';

const STATES = { awake: 'Awake', asleep: 'Asleep', unopened: 'Not opened' };
const COUNT_MS = 400;

const icon = (src) => `<img src="assets/${src}" alt="" width="16" height="16">`;
const name = (src, text) => `<th scope="row" role="rowheader"><span class="tm-name">${icon(src)}${text}</span></th>`;
const figure = '<td class="tm-mb" role="cell"></td>';

function setHeat(cell, mb, hottest) {
  cell.textContent = formatMb(mb);
  cell.style.setProperty('--heat', hottest ? (mb / hottest).toFixed(3) : 0);
}

export function setUpMemory() {
  whenNear('#memory', (section) => {
    const $ = (selector) => section.querySelector(selector);
    const data = JSON.parse($('#memory-data').textContent);
    const on = new Map(data.apps.map((app) => [app.id, app.on]));
    const state = new Map(data.apps.map((app) => [app.id, app.state]));
    let gigabytes = 8;
    let measured = null;

    // ------------------------------------------------ what is drawn once
    const without = $('[data-without]');
    const parts = $('[data-with]');
    without.innerHTML = `<tr class="tm-group"><th scope="rowgroup" colspan="3"></th></tr>${data.apps.map((app) =>
      `<tr data-row="${app.id}">${name(`services/${app.id}.svg`, app.name)}<td></td>${figure}</tr>`).join('')}`;
    parts.innerHTML = `<tr class="tm-part" role="row" data-row="itself">${name('brand/oriole-mark.svg', 'oriole itself')}<td role="cell"></td>${figure}</tr>${data.apps.map((app) =>
      `<tr class="tm-part" role="row" data-row="${app.id}">${name(`services/${app.id}.svg`, app.name)}<td role="cell"><span class="state"><span class="state-choice" role="radiogroup" aria-label="${app.name} in oriole">${
        Object.entries(STATES).map(([id, label]) => `<button type="button" role="radio" aria-checked="${id === app.state}" data-value="${id}">${label}</button>`).join('')
      }</span><svg aria-hidden="true"><use href="assets/icons.svg#pause"/></svg></span></td>${figure}</tr>`).join('')}`;
    const segments = ['itself', ...data.apps.map((app) => app.id)].map((id) => `<span data-app="${id}"></span>`).join('');
    for (const bar of section.querySelectorAll('[data-bar]')) bar.innerHTML = segments;
    const key = $('[data-key]');
    key.innerHTML = `<li data-app="itself">oriole itself</li>${data.apps.map((app) => `<li data-app="${app.id}">${app.name}</li>`).join('')}<li class="is-hatched" data-app="itself" data-asleep>Asleep</li>`;
    $('[data-sources]').innerHTML = Object.values(data.sources).map(({ label, url }, at) =>
      `<li id="source-${at + 1}"><a href="${url}" rel="noopener">${label}</a></li>`).join('');
    const longDate = (iso) => new Intl.DateTimeFormat('en-GB', { dateStyle: 'long', timeZone: 'UTC' }).format(new Date(iso));
    $('[data-checked]').textContent = longDate(data.checked);

    // --------------------------------------------------------- the number
    const big = $('[data-big]');
    let seen = reduced();
    let target = 0;
    let shown = 0;
    let frame;
    const write = (mb) => {
      shown = mb;
      big.querySelector('[data-back]').textContent = formatMb(mb);
    };
    function countTo(mb) {
      target = mb;
      if (!seen) return;
      cancelAnimationFrame(frame);
      if (reduced() || mb === shown) {
        write(mb);
        return;
      }
      const from = shown;
      const start = performance.now();
      const step = (now) => {
        const left = 1 - Math.min(1, Math.max(0, now - start) / COUNT_MS);
        // The same curve as --ease-out.
        write(mb + (from - mb) * left ** 5);
        if (left) frame = requestAnimationFrame(step);
      };
      frame = requestAnimationFrame(step);
    }
    big.innerHTML = '<b data-back></b> <span data-word>back</span>';
    write(0);

    function result({ rows, itself, back }) {
      const none = back <= 0;
      const basis = $('[data-basis]');
      basis.textContent = basisOf(rows, measured);
      basis.hidden = none;
      $('.memory-tag').hidden = none;
      big.classList.toggle('is-none', none);
      big.querySelector('[data-back]').hidden = none;
      big.querySelector('[data-word]').textContent = none ? 'No memory back yet' : 'back';
      const line = $('[data-line]');
      const dock = $('[data-dock]');
      if (none) {
        cancelAnimationFrame(frame);
        target = shown = 0;
        const own = formatMb(itself);
        if (!rows.length) line.textContent = "Pick the apps you'd usually keep open to see what comes back.";
        else if (rows.every((row) => row.state === 'awake')) line.textContent = `With everything awake, oriole uses about what the apps do, plus about ${own} of its own. Let a few services sleep to see the difference.`;
        else line.textContent = `So far this gives back less than the ${own} oriole uses itself. Let more services sleep to see the difference.`;
        dock.innerHTML = '<b>No memory back yet</b>';
        return `No memory back yet. ${line.textContent}`;
      }
      const percent = shareOf(back, gigabytes);
      const share = percent ? `${percent}%` : 'less than 1%';
      const about = percent ? 'about ' : '';
      const article = gigabytes === 8 ? 'an' : 'a';
      line.innerHTML = `for your browser, your games and everything else. That's ${about}<b>${share}</b> of ${article} <b>${gigabytes}&nbsp;GB</b> PC.`;
      dock.innerHTML = `<b>${formatMb(back)} back</b> · ${share} of ${gigabytes} GB`;
      countTo(back);
      return `Estimate: ${formatMb(back)} back. That's ${about}${share} of ${article} ${gigabytes} GB PC. ${basis.textContent}`;
    }

    // ------------------------------------------------------ what follows
    function bar(side, total, used) {
      for (const segment of $(`[data-bar="${side}"]`).children) {
        const part = used.find((one) => one.id === segment.dataset.app);
        segment.style.setProperty('--w', `${((part?.mb ?? 0) / (gigabytes * 1024)) * 100}%`);
        segment.classList.toggle('is-hatched', !!part?.asleep);
      }
      $(`[data-of="${side}"]`).textContent = `${formatMb(total)} of ${gigabytes} GB`;
      $(`[data-share="${side}"]`).textContent = `${shareOf(total, gigabytes)}%`;
      $(`[data-parts="${side}"]`).textContent = used.length
        ? `${used.map((part) => `${part.name} ${formatMb(part.mb)}${part.asleep ? ', asleep' : ''}`).join('; ')}.`
        : 'Nothing is open.';
    }

    function render() {
      const picked = Object.fromEntries(data.apps.filter((app) => on.get(app.id)).map((app) => [app.id, state.get(app.id)]));
      const sums = compare(data, picked, measured);
      const hottest = Math.max(sums.inOriole, ...sums.rows.map((row) => row.separate));
      without.querySelector('.tm-group th').textContent = `Apps (${sums.rows.length})`;
      setHeat(parts.querySelector('[data-row="itself"] .tm-mb'), sums.itself, hottest);
      setHeat($('[data-total]'), sums.inOriole, hottest);
      for (const app of data.apps) {
        const row = sums.rows.find((one) => one.id === app.id);
        const [before, after] = [without, parts].map((body) => body.querySelector(`[data-row="${app.id}"]`));
        before.hidden = after.hidden = !row;
        key.querySelector(`[data-app="${app.id}"]`).hidden = !row;
        if (!row) continue;
        setHeat(before.querySelector('.tm-mb'), row.separate, hottest);
        setHeat(after.querySelector('.tm-mb'), row.inOriole, hottest);
        after.classList.toggle('is-asleep', row.state === 'asleep');
        after.classList.toggle('is-unopened', row.state === 'unopened');
      }
      key.querySelector('[data-asleep]').hidden = !sums.rows.some((row) => row.state === 'asleep');

      const named = sums.rows.map((row) => ({ ...row, name: data.apps.find((app) => app.id === row.id).name }));
      bar('without', sums.separate, named.map(({ id, name: label, separate }) => ({ id, name: label, mb: separate })));
      bar('with', sums.inOriole, [
        { id: 'itself', name: 'oriole itself', mb: sums.itself },
        ...named.filter((row) => row.inOriole).map((row) => ({ id: row.id, name: row.name, mb: row.inOriole, asleep: row.state === 'asleep' })),
      ]);
      return result(sums);
    }

    // Said once the visitor stops, not at every click.
    let saying;
    function update() {
      const sentence = render();
      clearTimeout(saying);
      saying = setTimeout(() => { $('[data-said]').textContent = sentence; }, 500);
    }

    // ----------------------------------------------------- the switches
    for (const chip of section.querySelectorAll('[data-app][aria-pressed]')) {
      chip.addEventListener('click', () => {
        const pressed = !on.get(chip.dataset.app);
        on.set(chip.dataset.app, pressed);
        chip.setAttribute('aria-pressed', String(pressed));
        chip.querySelector('use').setAttribute('href', `assets/icons.svg#${pressed ? 'check' : 'plus'}`);
        update();
      });
    }
    for (const app of data.apps) {
      setUpRadios(parts.querySelector(`[data-row="${app.id}"] [role="radiogroup"]`), (value) => {
        state.set(app.id, value);
        update();
      });
    }
    setUpRadios($('[data-ram]'), (value) => {
      gigabytes = Number(value);
      update();
    });
    setUpRadios($('.tm-switch'), (side) => { $('.tm-room').dataset.show = side; });
    const fold = $('.tm-fold');
    fold.addEventListener('click', () => {
      parts.hidden = !parts.hidden;
      fold.setAttribute('aria-expanded', String(!parts.hidden));
    });
    // The sources are folded away, so a link to one opens them first.
    section.addEventListener('click', (event) => {
      if (event.target.closest('a[href^="#source-"]')) $('[data-notes]').open = true;
    });
    if (data.measured) setUpMeasured();

    /** The choice between the published figures and one real PC's. */
    function setUpMeasured() {
      const real = data.measured;
      const notes = [$('[data-asleep-note]'), $('[data-itself-note]')].map((note) => ({ note, words: note.innerHTML }));
      const instead = [
        '<b>Asleep</b> services are counted at what they used on that PC after going to sleep. One that wasn\'t measured is counted at a quarter of its figure.',
        real.orioleItselfMb && `<b>oriole itself</b> used ${formatMb(real.orioleItselfMb)} on that PC, without any service.`,
      ];
      const about = $('[data-measured-on]');
      about.textContent = `Measured on ${real.pc}, ${dateLabel(real.date, 'en-GB', 'UTC')}. Anything that wasn't measured keeps its published figure.`;
      const choice = $('[data-figures]');
      choice.hidden = false;
      setUpRadios(choice, (value) => {
        measured = value === 'measured' ? real : null;
        about.hidden = !measured;
        notes.forEach(({ note, words }, at) => { note.innerHTML = (measured && instead[at]) || words; });
        update();
      });
    }

    render();
    if (!seen) {
      whenSeen(big, () => {
        seen = true;
        countTo(target);
      }, 0.1);
    }

    // On small screens the result stays in sight, once a fifth of the screen
    // shows this section.
    new IntersectionObserver(([entry]) => $('[data-dock]').classList.toggle('is-up', entry.isIntersecting), { rootMargin: '0px 0px -20% 0px' }).observe(section);
  });
}
