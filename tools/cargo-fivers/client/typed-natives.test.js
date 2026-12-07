// Tests of the typed natives of the client bridge, run with Node:
//
//   node tools/cargo-fivers/client/typed-natives.test.js
//
// The section of fivers-client.js that makes the functions of the typed
// imports is cut out and run with stubs of the JS runtime of the game.
const fs = require('fs');
const path = require('path');
const src = fs.readFileSync(path.join(__dirname, 'fivers-client.js'), 'utf8');
const a = src.indexOf('    const SIGNATURE ='), b = src.indexOf('    // The imports of `fivers_native` that the module declares.');
const section = src.slice(a, b);
const mem = new ArrayBuffer(65536);
let u8 = new Uint8Array(mem), dv = new DataView(mem), memorySize = mem.byteLength;
let textBuffer = new Uint8Array(16), returnLength = 0;
const env = `
  const KIND_INT = 1, KIND_FLOAT = 3, KIND_VECTOR3 = 4, KIND_STRING = 5, ERR_NATIVE = -1;
  function refresh() {}
  function view() { return dv; }
  function setError(s, m) { lastError = m; return s; }
  function textArg(p, n) { return Buffer.from(u8.subarray(p, p + n)).toString(); }
  function setReturnText(t) { const b = Buffer.from(t); if (textBuffer.length < b.length) textBuffer = new Uint8Array(b.length); textBuffer.set(b); returnLength = b.length; return b.length; }
`;
const api = new Function('u8', 'dv', 'memorySize', 'textBufferRef', 'state',
  `let textBuffer = textBufferRef; let returnLength = 0; let lastError = null;\n${env}\n${section}\n` +
  `return { typedSource, writeGuestText, setStatus: (p) => { statusPtr = p; }, get text() { return textBuffer.subarray(0, returnLength); }, get error() { return lastError; } };`
)(u8, dv, memorySize, textBuffer, {});
function make(name, f) {
  const s = api.typedSource(name);
  const mk = new Function('f', 'fa', 'sa', 'C', 'nf', 'view', 'wt', 'm', 'Z', 'pending', 'flush',
    `${s.prelude}return function (${s.formals.join(', ')}) {\n${s.body}};`);
  const C = { pointerValueIntInitialized: (v) => ({ out: 'int', v }), pointerValueFloatInitialized: (v) => ({ out: 'float', v }), pointerValueVector: () => ({ out: 'vec' }) };
  return mk(f, (x) => x, (p, n) => api.text, C, (h, e) => { throw e; }, () => dv, api.writeGuestText, 'meta', [0, 0, 0], () => false, () => {});
}
if (a < 0 || b < 0) throw new Error('the typed-native section of fivers-client.js was not found');
let ok = true;
const check = (what, cond) => { console.log(`${cond ? 'ok  ' : 'FAIL'} ${what}`); ok = ok && cond; };

// 9 out-params: past the 8 buffers, the pointerValue path and the array of results.
const nine = make('0123456789abcdef:iIIIIIIIII>v', (hi, lo, ...args) => {
  check('nine out-params use pointerValue', args.slice(1).every((x) => x && x.out === 'int'));
  return [1, 2, 3, 4, 5, 6, 7, 8, 9];
});
nine(5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1000);
check('nine values in the out area', [...Array(9).keys()].every((i) => dv.getInt32(1000 + 4 * i, true) === i + 1));

// 2 out-params: typed arrays, initial values, no array of results.
const two = make('0123456789abcdee:FV>i', (hi, lo, b0, b1, meta) => {
  check('float buffer has the initial value', b0 instanceof Float32Array && b0[0] === 2.5 && b0.buffer.byteLength === 8);
  check('vector buffer is 24 zeroed bytes', b1 instanceof Float32Array && b1.buffer.byteLength === 24 && b1.every((x) => x === 0));
  b0[0] = 7.25; b1[0] = 1; b1[2] = 2; b1[4] = 3; b1[1] = 99;
  return true;
});
const r = two(2.5, 2000);
check('bool result', r === 1);
check('float then vector in the out area', dv.getFloat32(2000, true) === 7.25 && dv.getFloat32(2004, true) === 1 && dv.getFloat32(2008, true) === 2 && dv.getFloat32(2012, true) === 3);

// String results: short ASCII, non-ASCII, longer than cap, nil.
const str = (v) => make('00000000e5e9ebbb:>s', () => v);
check('ascii string at dst', str('hello')(3000, 256) === 5 && Buffer.from(u8.subarray(3000, 3005)).toString() === 'hello');
const caffe = 'caffè ☕';
const n = str(caffe)(3100, 256);
check('utf-8 string at dst', n === Buffer.byteLength(caffe) && Buffer.from(u8.subarray(3100, 3100 + n)).toString() === caffe);
const long = 'x'.repeat(300);
const ln = str(long)(3500, 256);
check('long string in the return buffer', ln === 300 && Buffer.from(api.text).toString() === long && u8[3500] !== 120);
check('nil string', str(null)(3000, 256) === -1);
process.exit(ok ? 0 : 1);
