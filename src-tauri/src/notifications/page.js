// Web notifications for service pages on macOS, where WebKit has none to offer
// an app. It stands in for a browser's: pages see whether they may notify, and
// what they send goes to oriole, which decides what to do with it. Nothing here
// is trusted. Rust takes the sender's origin from WebKit, not from this script.
(() => {
  const CHANNEL = 'orioleNotification';
  const RECEIVER = '__orioleNotifications';
  if (Object.prototype.hasOwnProperty.call(window, RECEIVER)) return;

  let granted = __GRANTED__;
  let next = 1;
  const live = new Map();
  const watchers = new Set();
  const permission = () => (granted ? 'granted' : 'denied');
  const text = (value, limit) => (value == null ? '' : String(value).slice(0, limit));
  const post = (message) => {
    try {
      window.webkit.messageHandlers[CHANNEL].postMessage(message);
    } catch {
      // Closing, or not one of oriole's service pages.
    }
  };

  const handlers = (type, names) => {
    for (const name of names) {
      const set = new WeakMap();
      Object.defineProperty(type.prototype, `on${name}`, {
        configurable: true,
        enumerable: true,
        get() {
          return set.get(this)?.handler ?? null;
        },
        set(handler) {
          const old = set.get(this);
          if (old) this.removeEventListener(name, old.listener);
          set.delete(this);
          if (typeof handler !== 'function') return;
          const listener = (event) => handler.call(this, event);
          set.set(this, { handler, listener });
          this.addEventListener(name, listener);
        },
      });
    }
  };

  class Notification extends EventTarget {
    #id = next++;
    #title;
    #options;

    static get permission() {
      return permission();
    }

    static get maxActions() {
      return 0;
    }

    static requestPermission(callback) {
      const answer = permission();
      if (typeof callback === 'function') queueMicrotask(() => callback(answer));
      return Promise.resolve(answer);
    }

    constructor(title, options) {
      if (arguments.length === 0) {
        throw new TypeError("Failed to construct 'Notification': 1 argument required, but only 0 present.");
      }
      super();
      this.#title = String(title);
      this.#options = { ...options };
      const id = this.#id;
      // Also sent without permission, as the history may still list it.
      post({
        kind: 'show',
        id,
        title: text(this.#title, 500),
        body: text(this.#options.body, 2000),
        tag: text(this.#options.tag, 200),
        silent: this.#options.silent === true,
      });
      if (!granted) {
        queueMicrotask(() => this.dispatchEvent(new Event('error')));
        return;
      }
      live.set(id, this);
      if (live.size > 100) live.delete(live.keys().next().value);
      queueMicrotask(() => this.dispatchEvent(new Event('show')));
    }

    close() {
      if (!live.delete(this.#id)) return;
      post({ kind: 'close', id: this.#id });
      queueMicrotask(() => this.dispatchEvent(new Event('close')));
    }

    get title() {
      return this.#title;
    }
    get body() {
      return text(this.#options.body);
    }
    get tag() {
      return text(this.#options.tag);
    }
    get icon() {
      return text(this.#options.icon);
    }
    get badge() {
      return text(this.#options.badge);
    }
    get lang() {
      return text(this.#options.lang);
    }
    get dir() {
      return this.#options.dir ?? 'auto';
    }
    get data() {
      return this.#options.data ?? null;
    }
    get silent() {
      return this.#options.silent ?? null;
    }
    get requireInteraction() {
      return this.#options.requireInteraction === true;
    }
  }
  handlers(Notification, ['click', 'close', 'error', 'show']);
  Object.defineProperty(Notification.prototype, Symbol.toStringTag, {
    configurable: true,
    value: 'Notification',
  });
  Object.defineProperty(window, 'Notification', {
    configurable: true,
    writable: true,
    value: Notification,
  });

  // Only where WebKit has it, so that pages don't count on push messages.
  const registration = window.ServiceWorkerRegistration?.prototype;
  if (registration && 'showNotification' in registration) {
    Object.defineProperty(registration, 'showNotification', {
      configurable: true,
      writable: true,
      value: function showNotification(title, options) {
        if (!granted) return Promise.reject(new TypeError('No notification permission has been granted for this origin.'));
        new Notification(title, options);
        return Promise.resolve();
      },
    });
  }

  class NotificationPermission extends EventTarget {
    get name() {
      return 'notifications';
    }
    get state() {
      return permission();
    }
  }
  handlers(NotificationPermission, ['change']);
  const permissions = window.Permissions?.prototype;
  if (permissions?.query) {
    const query = permissions.query;
    permissions.query = function (descriptor) {
      if (descriptor?.name !== 'notifications') return query.apply(this, arguments);
      const status = new NotificationPermission();
      watchers.add(status);
      return Promise.resolve(status);
    };
  }

  // oriole's side: whether alerts are on, and a banner that was clicked.
  Object.defineProperty(window, RECEIVER, {
    value: Object.freeze({
      allow(value) {
        if (granted === !!value) return;
        granted = !!value;
        for (const status of watchers) status.dispatchEvent(new Event('change'));
      },
      clicked(id) {
        live.get(id)?.dispatchEvent(new Event('click', { cancelable: true }));
      },
    }),
  });
})();
