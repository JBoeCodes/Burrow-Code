import { readFileSync } from 'node:fs';
import { createContext, runInContext } from 'node:vm';
import { test } from 'node:test';
import assert from 'node:assert/strict';

test('only a well-typed parent policy permits texture, without writing saved answers', () => {
  const listeners = [], events = [], sent = [];
  const parent = { postMessage: m => sent.push(m) };
  const context = createContext({
    document: { readyState: 'loading', documentElement: { setAttribute() {}, removeAttribute() {} } },
    addEventListener: (name, cb) => { if (name === 'message') listeners.push(cb); },
    dispatchEvent: e => events.push(e.type), Event: class { constructor(type) { this.type = type; } },
    setTimeout() {}, clearTimeout() {}, parent,
  });
  context.window = context;
  runInContext(readFileSync(new URL('../src/components/sandbox-doc.js', import.meta.url), 'utf8'), context);
  const send = (data, source = parent) => listeners.forEach(cb => cb({ data, source }));
  const policy = { __hc: 1, kind: 'motion', reducedMotion: false, textureAllowed: true };
  assert.equal(context.burrowCanvas.textureAllowed, false);
  send(policy, {});
  assert.equal(context.burrowCanvas.textureAllowed, false);
  send({ ...policy, textureAllowed: 'true' });
  assert.equal(context.burrowCanvas.textureAllowed, false);
  send(policy);
  assert.equal(context.burrowCanvas.textureAllowed, true);
  assert.equal(Reflect.set(context.burrowCanvas, 'textureAllowed', false), false);
  send({ ...policy, reducedMotion: true });
  assert.equal(context.burrowCanvas.textureAllowed, false);
  assert.deepEqual(events.filter(t => t.startsWith('burrow-')), ['burrow-texture', 'burrow-texture']);
  send({ ...policy, textureLevel: 'quiet' });
  assert.equal(context.burrowCanvas.textureLevel, 'quiet');
  assert.equal(Reflect.set(context.burrowCanvas, 'textureLevel', 'full'), false);
  send(policy);
  assert.equal(context.burrowCanvas.textureLevel, 'full');
  assert.deepEqual(sent, []);
});

test('the host runtime removes WebRTC before artifact code and prevents restoring it', () => {
  const original = class PeerConnection {};
  const context = createContext({
    RTCPeerConnection: original, webkitRTCPeerConnection: original,
    document: { readyState: 'loading' },
    addEventListener() {}, setTimeout() {}, clearTimeout() {},
  });
  context.window = context;
  runInContext(readFileSync(new URL('../src/components/sandbox-doc.js', import.meta.url), 'utf8'), context);
  for (const key of ['RTCPeerConnection', 'webkitRTCPeerConnection']) {
    assert.equal(context[key], undefined, key);
    assert.equal(Reflect.set(context, key, original), false, key);
    assert.equal(Object.getOwnPropertyDescriptor(context, key)?.configurable, false, key);
  }
});

test('a canvas saved before the 2026-12-02 rename reaches the runtime and its events by the former name', () => {
  const former = 'hollow';
  const listeners = [], events = [];
  const parent = { postMessage() {} };
  const context = createContext({
    document: { readyState: 'loading', documentElement: { setAttribute() {}, removeAttribute() {} } },
    addEventListener: (name, cb) => { if (name === 'message') listeners.push(cb); },
    dispatchEvent: e => events.push(e.type), Event: class { constructor(type) { this.type = type; } },
    setTimeout() {}, clearTimeout() {}, parent,
  });
  context.window = context;
  runInContext(readFileSync(new URL('../src/components/sandbox-doc.js', import.meta.url), 'utf8'), context);
  assert.equal(context[former + 'Canvas'], context.burrowCanvas);
  assert.equal(Reflect.set(context, former + 'Canvas', {}), false);
  listeners.forEach(cb => cb({ data: { __hc: 1, kind: 'motion', reducedMotion: false, textureAllowed: true }, source: parent }));
  assert.ok(events.includes('burrow-texture'), events.join());
  assert.ok(events.includes(former + '-texture'), events.join());
});
