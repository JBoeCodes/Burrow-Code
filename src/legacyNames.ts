/**
 * The app's former name, the WebView's half (the 2026-12-02 rename).
 *
 * Until 2026-12-02 this app was Hollow; that name is retired.
 * This module and `src-tauri/src/legacy_names.rs` hold every old-name
 * literal the move needs; nothing else in the tree spells it.
 *
 * - Local storage: every key the app saved as `hollow.*`, `hollow-*` or
 *   `hollow:*` is copied to its `burrow` name, then the old key is removed.
 *   A key that already exists under the new name is never overwritten (the
 *   old one is kept). Runs once per window, when `main.tsx` imports this
 *   module first, before any store reads a key. The WebKit folder itself
 *   was moved by the backend before the window opened.
 * - Old chats: their fences (`hollow-canvas`, `hollow-questions`, ...) read
 *   as today's names, so an old transcript still draws its canvases.
 */

const OLD = 'hollow';
const NEW = 'burrow';
const OLD_KEY = /^hollow[.:-]/;
const OLD_FENCE = 'hollow-';

/** The new name of a key saved under the old one, else null. */
export function renamedKey(key: string): string | null {
  return OLD_KEY.test(key) ? NEW + key.slice(OLD.length) : null;
}

/** Move every old-name key in `storage`; returns what moved, as `old → new`. */
export function migrateLegacyStorage(storage: Storage): string[] {
  const keys: string[] = [];
  for (let i = 0; i < storage.length; i++) {
    const key = storage.key(i);
    if (key !== null && renamedKey(key)) keys.push(key);
  }
  const moved: string[] = [];
  for (const key of keys) {
    const next = renamedKey(key)!;
    const value = storage.getItem(key);
    if (value === null || storage.getItem(next) !== null) continue;
    try {
      storage.setItem(next, value);
    } catch {
      continue; // Quota: the old key stays.
    }
    if (storage.getItem(next) === value) {
      storage.removeItem(key);
      moved.push(`${key} → ${next}`);
    }
  }
  return moved;
}

/** A fence language as today's name: `hollow-canvas` reads as `burrow-canvas`. */
export function currentFenceName(lang: string): string {
  return lang.startsWith(OLD_FENCE) ? `${NEW}-${lang.slice(OLD_FENCE.length)}` : lang;
}

const OLD_FENCE_LINE = /(^|\n)([ \t]*(?:`{3,}|~{3,})[ \t]*)hollow-/g;
// Agent-facing blocks in stored turns (`chat-intent`, `task-packet`,
// `forwarded`, `arrived`, `child-finished`, `mode`, ...).
const OLD_TAG = /<(\/?)hollow-([a-z][a-z-]*)(?=[\s>])/g;

/** A saved turn's text with its old fence and tag names read as today's
 *  (a stored chat is never rewritten; new turns are written new-name only). */
export function currentFences(text: string): string {
  if (!text || !text.includes(OLD)) return text;
  return text.replace(OLD_FENCE_LINE, `$1$2${NEW}-`).replace(OLD_TAG, `<$1${NEW}-$2`);
}

try {
  if (typeof localStorage !== 'undefined') {
    const moved = migrateLegacyStorage(localStorage);
    if (moved.length) console.info(`[name-migration] local storage: ${moved.join(', ')}`);
  }
} catch {
  // Storage unavailable (a sandboxed frame): nothing to move.
}
