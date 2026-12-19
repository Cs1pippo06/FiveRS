// Tests of how the client bridge ticks a module, run with Node:
//
//   node tools/cargo-fivers/client/tick-schedule.test.js
//
// The tick schedule of fivers-client.js and its tick handler are cut out and
// run against a copy of the JS scheduler of the game (citizen/scripting/v8/
// timer.js): a module that waits for nothing must leave it no tick handler.
const fs = require('fs');
const path = require('path');
const src = fs.readFileSync(path.join(__dirname, 'fivers-client.js'), 'utf8').replace(/\r\n/g, '\n');

function cut(from, to) {
  const a = src.indexOf(from), b = src.indexOf(to, a);
  if (a < 0 || b < 0) throw new Error(`fivers-client.js has no section from "${from}"`);
  return src.slice(a, b);
}

const schedule = cut('    let wakeAt = 0;', '    // Guest functions passed to other runtimes');
const handler = cut('        tickHandler = () => {', '        if (exports._initialize)');

// The scheduler of timer.js: tickers in an object, run by onTick in a for-in
// loop, which a ticker may remove itself from.
const tickers = {};
let tickerId = 0;
const scheduler = {
  setTick(callback) { tickers[++tickerId] = callback; return tickerId; },
  clearTick(id) { delete tickers[id]; },
  frame() { for (const id in tickers) tickers[id](); },
  get active() { return Object.keys(tickers).length; },
};

// The guest module: fivers_next_tick answers `next`, fivers_on_tick counts.
const guest = { next: 0, ticks: 0, onTick: null };
const exportsWith = (nextTick) => Object.assign(
  { fivers_on_tick() { guest.ticks++; if (guest.onTick) guest.onTick(); } },
  nextTick ? { fivers_next_tick: () => guest.next } : {});

let clock = 1000;
function bridge(exports) {
  return new Function('exports', 'setTick', 'clearTick', 'GetGameTimer',
    `${schedule}
    function callGuest(where, fn) { try { return fn(); } finally { nextTick(); } }
    ${handler}
    return { call: (fn) => callGuest('call', fn) };`
  )(exports, scheduler.setTick, scheduler.clearTick, () => clock);
}

let ok = true;
const check = (what, cond) => { console.log(`${cond ? 'ok  ' : 'FAIL'} ${what}`); ok = ok && cond; };
const frames = (n) => { guest.ticks = 0; for (let i = 0; i < n; i++) scheduler.frame(); return guest.ticks; };

const b = bridge(exportsWith(true));
check('the handler is registered before the main function', scheduler.active === 1);

guest.next = Infinity;
b.call(() => {});
check('a module that waits for nothing has no tick handler', scheduler.active === 0);
check('and is not ticked', frames(5) === 0);

guest.next = 0;
b.call(() => {});
check('a call that starts a task registers the handler again', scheduler.active === 1);
guest.onTick = () => { guest.next = Infinity; };
check('the task runs at the next frame', frames(1) === 1);
check('the handler removes itself when the task is done', scheduler.active === 0);
check('no tick after it', frames(3) === 0);
guest.onTick = null;

guest.next = 1500;
b.call(() => {});
check('a timer keeps the handler', scheduler.active === 1);
check('the module is not ticked before the deadline', frames(4) === 0);
clock = 1500;
guest.onTick = () => { guest.next = Infinity; };
check('the module is ticked at the deadline', frames(1) === 1);
check('and the handler goes once nothing waits', scheduler.active === 0);
guest.onTick = null;

b.call(() => {});
check('a call that starts nothing does not register the handler', scheduler.active === 0);

for (const id in tickers) delete tickers[id];
bridge(exportsWith(false)).call(() => {});
check('a module without fivers_next_tick keeps the handler', scheduler.active === 1);
check('and is ticked every frame', frames(3) === 3);

if (!ok) process.exit(1);
console.log('tick schedule: all checks passed');
