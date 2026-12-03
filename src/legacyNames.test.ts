import { describe, expect, it } from 'vitest';
import { currentFenceName, currentFences, migrateLegacyStorage, renamedKey } from './legacyNames';
import { parseSegments } from './chatSegments';

class MemoryStorage implements Storage {
  private items = new Map<string, string>();
  failNext = false;
  get length() { return this.items.size; }
  clear() { this.items.clear(); }
  getItem(key: string) { return this.items.has(key) ? this.items.get(key)! : null; }
  key(i: number) { return [...this.items.keys()][i] ?? null; }
  removeItem(key: string) { this.items.delete(key); }
  setItem(key: string, value: string) {
    if (this.failNext) { this.failNext = false; throw new Error('quota'); }
    this.items.set(key, String(value));
  }
}

describe('the move from the former name (JBOE-240)', () => {
  it('names each old key, and only those', () => {
    expect(renamedKey('hollow.railWidth')).toBe('burrow.railWidth');
    expect(renamedKey('hollow-theme')).toBe('burrow-theme');
    expect(renamedKey('hollow:gate')).toBe('burrow:gate');
    expect(renamedKey('theme')).toBeNull();
    expect(renamedKey('hollowed')).toBeNull();
    expect(renamedKey('burrow.railWidth')).toBeNull();
  });

  it('moves old keys once, never over a new one, and keeps an old key it could not copy', () => {
    const s = new MemoryStorage();
    s.setItem('hollow.railWidth', '280');
    s.setItem('hollow-theme', 'dark');
    s.setItem('hollow.lastConversation', 'old');
    s.setItem('burrow.lastConversation', 'new');
    s.setItem('theme', 'light');
    expect(migrateLegacyStorage(s).sort()).toEqual(['hollow-theme → burrow-theme', 'hollow.railWidth → burrow.railWidth']);
    expect(s.getItem('burrow.railWidth')).toBe('280');
    expect(s.getItem('hollow.railWidth')).toBeNull();
    expect(s.getItem('burrow.lastConversation')).toBe('new');
    expect(s.getItem('hollow.lastConversation')).toBe('old');
    expect(s.getItem('theme')).toBe('light');
    expect(migrateLegacyStorage(s)).toEqual([]);

    const full = new MemoryStorage();
    full.setItem('hollow.draft.a', 'text');
    full.failNext = true;
    expect(migrateLegacyStorage(full)).toEqual([]);
    expect(full.getItem('hollow.draft.a')).toBe('text');
  });

  it('reads an old chat\'s fences as today\'s', () => {
    expect(currentFenceName('hollow-canvas')).toBe('burrow-canvas');
    expect(currentFenceName('hollow-questions')).toBe('burrow-questions');
    expect(currentFenceName('python')).toBe('python');
    const segs = parseSegments('Here:\n\n```hollow-canvas\n<hc-canvas id="a"></hc-canvas>\n```\n\n```hollow-next\nShip it\n```');
    expect(segs.map(s => s.kind)).toEqual(['md', 'canvas']);
  });

  it('reads a saved turn\'s old fences and tags as today\'s, and leaves other text alone', () => {
    const old = '<hollow-chat-intent>x</hollow-chat-intent>\n\nAnswer:\n```hollow-canvas-answer\n{"a":1}\n```\n  ~~~hollow-questions\nq\n~~~\nhollow-canvas in prose';
    expect(currentFences(old)).toBe('<burrow-chat-intent>x</burrow-chat-intent>\n\nAnswer:\n```burrow-canvas-answer\n{"a":1}\n```\n  ~~~burrow-questions\nq\n~~~\nhollow-canvas in prose');
    expect(currentFences('```burrow-canvas\nx\n```')).toBe('```burrow-canvas\nx\n```');
  });

  it('reads old agent-facing blocks as today\'s, with or without attributes', () => {
    expect(currentFences('<hollow-task-packet id="x">a</hollow-task-packet>\n<hollow-forwarded>b</hollow-forwarded>'))
      .toBe('<burrow-task-packet id="x">a</burrow-task-packet>\n<burrow-forwarded>b</burrow-forwarded>');
    expect(currentFences('a <hollowish> tag')).toBe('a <hollowish> tag');
  });

  it('leaves another project\'s sample, an unrelated tag and a block away from the start exactly as written', () => {
    const turn = [
      'The <hollow-foo> tag is part of another project, not this app.',
      '<hollow-chat-intent>quoted mid-turn</hollow-chat-intent>',
      '```nix',
      '{ hollow-canvas = true; }',
      '```hollow-canvas',
      '```',
      '````md',
      '```hollow-canvas',
      '<hc-canvas id="doc"></hc-canvas>',
      '```',
      '````',
      '```hollow-config',
      'theme = "dark"',
      '```',
    ].join('\n');
    expect(currentFences(turn)).toBe(turn);
    expect(currentFenceName('hollow-config')).toBe('hollow-config');
  });
});
