// Whether anyone could see oriole's window: not while it is minimised or in the
// tray. The page itself isn't told, so the window is asked whenever it may have
// changed, which is when it is resized or the active window changes.
import { getCurrentWindow } from '@tauri-apps/api/window';
import { windowActive } from './windowActive.svelte';

class WindowShown {
  current = $state(true);

  /** Follows the window. Returns a cleanup. */
  start() {
    const appWindow = getCurrentWindow();
    let disposed = false;
    let unlisten: (() => void) | undefined;
    const ask = async () => {
      // Without an answer, count on being seen.
      const shown = await Promise.all([appWindow.isVisible(), appWindow.isMinimized()])
        .then(([visible, minimized]) => visible && !minimized)
        .catch(() => true);
      if (!disposed) this.current = shown;
    };
    void appWindow.onResized(ask).then((stop) => {
      if (disposed) stop();
      else unlisten = stop;
    }).catch(() => {});
    const stopAsking = $effect.root(() => {
      $effect(() => {
        void windowActive.current;
        void ask();
      });
    });
    return () => {
      disposed = true;
      unlisten?.();
      stopAsking();
    };
  }
}

export const windowShown = new WindowShown();
