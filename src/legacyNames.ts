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

/** The app's own fence languages, as written before the rename. */
const OLD_FENCES = ['canvas', 'canvas-answer', 'next', 'questions', 'whiteboard', 'verdict'].map(n => `${OLD}-${n}`);
/** The app's own agent-facing blocks a stored user turn opens with. */
const OLD_BLOCKS = [
  'clock', 'forwarded', 'arrived', 'task-packet', 'child-finished', 'workspace-shared',
  'visual-guide', 'chat-mode', 'chat-intent', 'mode',
].map(n => `${OLD}-${n}`);

/** A fence language as today's name: only the app's own (`hollow-canvas`
 *  reads as `burrow-canvas`); any other language, such as one from
 *  another project's sample, is left as written. */
export function currentFenceName(lang: string): string {
  return OLD_FENCES.includes(lang) ? `${NEW}${lang.slice(OLD.length)}` : lang;
}

const FENCE_OPEN = /^([ \t]*)(`{3,}|~{3,})([ \t]*)([^`\s]*)(.*)$/;

/** A saved turn's text with the app's own old fence and block names read
 *  as today's. Only where the app put them: a fence opener outside any other
 *  fence whose language is one of the app's own, and the blocks a turn opens
 *  with. Code samples, prose and any other tag are left exactly as written.
 *  A stored chat is never rewritten; new turns are written new-name only. */
export function currentFences(text: string): string {
  if (!text || !text.includes(OLD)) return text;
  return currentFenceLines(currentLeadingBlocks(text));
}

function currentFenceLines(text: string): string {
  const lines = text.split('\n');
  let open: { char: string; len: number } | null = null;
  for (let i = 0; i < lines.length; i++) {
    const m = FENCE_OPEN.exec(lines[i]);
    if (!m) continue;
    const [, indent, marks, gap, lang, rest] = m;
    if (open) {
      if (marks[0] === open.char && marks.length >= open.len && !lang && !rest.trim()) open = null;
      continue;
    }
    open = { char: marks[0], len: marks.length };
    if (OLD_FENCES.includes(lang)) lines[i] = `${indent}${marks}${gap}${currentFenceName(lang)}${rest}`;
  }
  return lines.join('\n');
}

function currentLeadingBlocks(text: string): string {
  let out = '';
  let rest = text;
  for (;;) {
    const lead = /^\s*/.exec(rest)![0];
    const after = rest.slice(lead.length);
    const name = OLD_BLOCKS.find(b => after.startsWith(`<${b}>`) || after.startsWith(`<${b} `));
    if (!name) break;
    const close = `</${name}>`;
    const end = after.indexOf(close);
    if (end < 0) break;
    const fresh = `${NEW}${name.slice(OLD.length)}`;
    out += lead + `<${fresh}` + after.slice(name.length + 1, end) + `</${fresh}>`;
    rest = after.slice(end + close.length);
  }
  return out + rest;
}

try {
  if (typeof localStorage !== 'undefined') {
    const moved = migrateLegacyStorage(localStorage);
    if (moved.length) console.info(`[name-migration] local storage: ${moved.join(', ')}`);
  }
} catch {
  // Storage unavailable (a sandboxed frame): nothing to move.
}
