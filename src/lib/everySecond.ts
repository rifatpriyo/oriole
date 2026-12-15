/**
 * Runs `tick` at once, and then on every second of the wall clock, so that
 * everything counting down changes together. The time it passes on is that whole
 * second: a timer that fires a little late never makes a count skip one.
 * Returns a cleanup.
 */
export function everySecond(tick: (now: number) => void): () => void {
  let timer: ReturnType<typeof setTimeout>;
  const wait = () => {
    timer = setTimeout(() => {
      tick(Math.round(Date.now() / 1000) * 1000);
      wait();
    }, 1000 - (Date.now() % 1000));
  };
  tick(Date.now());
  wait();
  return () => clearTimeout(timer);
}
