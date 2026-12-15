/** Tab stays inside a card that lies over everything. `card` itself may hold the keyboard too. */
export function keepTabInside(event: KeyboardEvent, card: HTMLElement) {
  if (event.key !== 'Tab') return;
  const stops = [...card.querySelectorAll<HTMLElement>('button:not(:disabled), textarea, [tabindex="0"]')]
    .filter((node) => !node.closest('[inert]'));
  const first = stops[0];
  const last = stops.at(-1);
  const at = document.activeElement;
  if (!first || !last) {
    event.preventDefault();
  } else if (event.shiftKey && (at === first || at === card)) {
    event.preventDefault();
    last.focus();
  } else if (!event.shiftKey && at === last) {
    event.preventDefault();
    first.focus();
  }
}
