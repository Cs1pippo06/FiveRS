// FiveRS client bridge: runs a FiveRS script (.wasm) in the JS runtime of the
// game client. It provides the host ABI (docs/abi.md) on top of the Citizen
// functions of the JS runtime, so the same SDK runs on server and client.
//
// The resource lists this file as its only client script, and the module in
// `files`, named by the metadata `fivers_client_script`. `cargo fivers build`
// writes both for a crate with `package.metadata.fivers.side = "client"`.
(() => {
    'use strict';

    const resourceName = GetCurrentResourceName();
    const scriptFile = GetResourceMetadata(resourceName, 'fivers_client_script', 0) || 'client.wasm';

    const OK = 0, ERR_NATIVE = -1, ERR_BOUNDS = -2, ERR_ARGS = -3, ERR_TYPE = -4, ERR_STATE = -5, ERR_REF = -6;
    const TAG_INT = 0, TAG_FLOAT = 1, TAG_STRING = 2, TAG_OUT_INT = 3, TAG_OUT_FLOAT = 4, TAG_OUT_VECTOR = 5;
    const KIND_VOID = 0, KIND_INT = 1, KIND_LONG = 2, KIND_FLOAT = 3, KIND_VECTOR3 = 4, KIND_STRING = 5, KIND_OBJECT = 6;
    const MAX_ARGS = 32, MAX_OUTS = 15, MAX_DEPTH = 16;

    // --- UTF-8 -----------------------------------------------------------------

    function utf8Encode(text) {
        const out = [];
        for (let i = 0; i < text.length; i++) {
            let c = text.charCodeAt(i);
            if (c >= 0xd800 && c < 0xdc00 && i + 1 < text.length) {
                const d = text.charCodeAt(i + 1);
                if (d >= 0xdc00 && d < 0xe000) {
                    c = 0x10000 + ((c - 0xd800) << 10) + (d - 0xdc00);
                    i++;
                }
            }
            if (c < 0x80) out.push(c);
            else if (c < 0x800) out.push(0xc0 | (c >> 6), 0x80 | (c & 63));
            else if (c < 0x10000) out.push(0xe0 | (c >> 12), 0x80 | ((c >> 6) & 63), 0x80 | (c & 63));
            else out.push(0xf0 | (c >> 18), 0x80 | ((c >> 12) & 63), 0x80 | ((c >> 6) & 63), 0x80 | (c & 63));
        }
        return Uint8Array.from(out);
    }

    function utf8Decode(bytes) {
        let text = '';
        for (let i = 0; i < bytes.length;) {
            const b = bytes[i];
            let c, n;
            if (b < 0x80) { c = b; n = 1; }
            else if (b >= 0xc2 && b < 0xe0) { c = b & 31; n = 2; }
            else if (b >= 0xe0 && b < 0xf0) { c = b & 15; n = 3; }
            else if (b >= 0xf0 && b < 0xf5) { c = b & 7; n = 4; }
            else { text += '�'; i++; continue; }
            if (i + n > bytes.length) { text += '�'; break; }
            let valid = true;
            for (let k = 1; k < n; k++) {
                const cont = bytes[i + k];
                if ((cont & 0xc0) !== 0x80) { valid = false; break; }
                c = (c << 6) | (cont & 63);
            }
            if (!valid) { text += '�'; i++; continue; }
            text += String.fromCodePoint(c);
            i += n;
        }
        return text;
    }

    // Valid UTF-8 without NULs: it goes to a native as a string, which
    // the runtime encodes back to the same bytes.
    function isText(bytes) {
        for (let i = 0; i < bytes.length;) {
            const b = bytes[i];
            if (b === 0) return false;
            if (b < 0x80) { i++; continue; }
            let n, min;
            if (b >= 0xc2 && b < 0xe0) { n = 2; min = 0x80; }
            else if (b >= 0xe0 && b < 0xf0) { n = 3; min = 0x800; }
            else if (b >= 0xf0 && b < 0xf5) { n = 4; min = 0x10000; }
            else return false;
            if (i + n > bytes.length) return false;
            let c = b & (0xff >> (n + 1));
            for (let k = 1; k < n; k++) {
                const cont = bytes[i + k];
                if ((cont & 0xc0) !== 0x80) return false;
                c = (c << 6) | (cont & 63);
            }
            if (c < min || c > 0x10ffff || (c >= 0xd800 && c < 0xe000)) return false;
            i += n;
        }
        return true;
    }

    // --- MessagePack, for OBJECT results (the runtime hands them over as JSON) ---

    function packValue(value, out) {
        if (value === null || value === undefined) out.push(0xc0);
        else if (value === false) out.push(0xc2);
        else if (value === true) out.push(0xc3);
        else if (typeof value === 'number') {
            if (Number.isInteger(value) && value >= -2147483648 && value <= 4294967295) {
                if (value >= 0 && value < 128) out.push(value);
                else if (value < 0 && value >= -32) out.push(value & 0xff);
                else if (value >= 0) out.push(0xce, value >>> 24, (value >>> 16) & 255, (value >>> 8) & 255, value & 255);
                else out.push(0xd2, (value >> 24) & 255, (value >> 16) & 255, (value >> 8) & 255, value & 255);
            } else {
                const view = new DataView(new ArrayBuffer(8));
                view.setFloat64(0, value);
                out.push(0xcb);
                for (let i = 0; i < 8; i++) out.push(view.getUint8(i));
            }
        } else if (typeof value === 'string') {
            const bytes = utf8Encode(value);
            const n = bytes.length;
            if (n < 32) out.push(0xa0 | n);
            else out.push(0xdb, n >>> 24, (n >>> 16) & 255, (n >>> 8) & 255, n & 255);
            for (const b of bytes) out.push(b);
        } else if (Array.isArray(value)) {
            const n = value.length;
            out.push(0xdd, n >>> 24, (n >>> 16) & 255, (n >>> 8) & 255, n & 255);
            for (const item of value) packValue(item, out);
        } else if (typeof value === 'object') {
            const keys = Object.keys(value);
            const n = keys.length;
            out.push(0xdf, n >>> 24, (n >>> 16) & 255, (n >>> 8) & 255, n & 255);
            for (const key of keys) {
                packValue(key, out);
                packValue(value[key], out);
            }
        } else out.push(0xc0);
    }

    function pack(value) {
        const out = [];
        packValue(value, out);
        return Uint8Array.from(out);
    }

    // --- the instance ------------------------------------------------------------

    let exports = null;
    let memory = null;
    // The return buffer: its first returnLength bytes.
    let returnBuffer = new Uint8Array(0), returnLength = 0;
    let textBuffer = new Uint8Array(256);
    const resultSlots = [];
    const refFunctions = new Map();

    // Views of the guest memory, made again only when it grew: growing
    // detaches the old buffer, which empties its views. memory.buffer is a
    // call into the engine, too slow to make at each native call.
    let memoryBuffer = null, u8 = new Uint8Array(0), dv = null, memorySize = 0;

    function refresh() {
        if (u8.length === 0) {
            memoryBuffer = memory.buffer;
            u8 = new Uint8Array(memoryBuffer);
            dv = new DataView(memoryBuffer);
            memorySize = memoryBuffer.byteLength;
        }
    }

    const view = () => { refresh(); return dv; };
    const bytes = () => { refresh(); return u8; };

    function inBounds(ptr, len) {
        if (memory === null) return false;
        refresh();
        return ptr + len <= memorySize;
    }

    function copyOut(ptr, len) {
        return bytes().slice(ptr, ptr + len);
    }

    function setReturn(buffer) {
        returnBuffer = buffer;
        returnLength = buffer.length;
        return returnLength;
    }

    // Puts the UTF-8 of text in the return buffer, a buffer kept from call
    // to call, and returns its length.
    function setReturnText(text) {
        const n = text.length;
        if (textBuffer.length < n * 3) textBuffer = new Uint8Array(Math.max(n * 3, textBuffer.length * 2));
        const out = textBuffer;
        let at = 0;
        for (let i = 0; i < n; i++) {
            let c = text.charCodeAt(i);
            if (c < 0x80) {
                out[at++] = c;
                continue;
            }
            if (c >= 0xd800 && c < 0xdc00 && i + 1 < n) {
                const d = text.charCodeAt(i + 1);
                if (d >= 0xdc00 && d < 0xe000) {
                    c = 0x10000 + ((c - 0xd800) << 10) + (d - 0xdc00);
                    i++;
                }
            }
            if (c < 0x800) {
                out[at++] = 0xc0 | (c >> 6);
                out[at++] = 0x80 | (c & 63);
            } else if (c < 0x10000) {
                out[at++] = 0xe0 | (c >> 12);
                out[at++] = 0x80 | ((c >> 6) & 63);
                out[at++] = 0x80 | (c & 63);
            } else {
                out[at++] = 0xf0 | (c >> 18);
                out[at++] = 0x80 | ((c >> 12) & 63);
                out[at++] = 0x80 | ((c >> 6) & 63);
                out[at++] = 0x80 | (c & 63);
            }
        }
        returnBuffer = out;
        returnLength = at;
        return at;
    }

    function setError(status, message) {
        setReturnText(message);
        return status;
    }

    function print(text) {
        Citizen.trace(text);
    }

    function printError(where, error) {
        const message = (error && error.stack) ? error.stack : String(error);
        print(`^1SCRIPT ERROR in ${resourceName} (${where}): ${message}^7\n`);
    }

    // Floats are pushed from JS numbers: an integral number would be pushed as
    // an int. The next double away from zero rounds to the same f32 and is not
    // integral (below 2^53).
    const f64 = new Float64Array(1);
    const f64Words = new Uint32Array(f64.buffer);
    const LOW_WORD = new Uint8Array(new Uint16Array([1]).buffer)[0] === 1 ? 0 : 1;

    function floatArg(value) {
        if (value !== 0 && Number.isInteger(value)) {
            f64[0] = value;
            // One more in the mantissa, without BigInt.
            if (f64Words[LOW_WORD] === 0xffffffff) {
                f64Words[LOW_WORD] = 0;
                f64Words[1 - LOW_WORD]++;
            } else {
                f64Words[LOW_WORD]++;
            }
            return f64[0];
        }
        return value;
    }

    const resultMeta = [];
    const invokeNativeByHash = Citizen.invokeNativeByHash;

    // RegisterResourceAsEventHandler: the scheduler hands the events of the
    // resource to the listeners of their name, raw (MessagePack) to these.
    const REGISTER_LO = 0xd233a168 | 0;
    const listened = new Set();

    function listen(name) {
        if (listened.has(name)) return;
        listened.add(name);
        addRawEventListener(name, (payload, source) => {
            const data = (payload instanceof Uint8Array) ? payload : new Uint8Array(payload);
            callGuest(`fivers_on_event (${name})`, () => withSpans(
                [utf8Encode(name), data, utf8Encode(source || '')],
                (...spans) => exports.fivers_on_event(...spans),
            ));
        });
    }

    // A string argument: a JS string when it is text, which the client's
    // type checks require, or null for binary data. Short ASCII strings come
    // from a cache by their bytes: scripts pass the same strings again and
    // again, and comparing bytes costs less than making a string.
    const STRING_CACHE_SLOTS = 256, STRING_CACHE_MAX = 64;
    const cachedBytes = new Array(STRING_CACHE_SLOTS).fill(null);
    const cachedTexts = new Array(STRING_CACHE_SLOTS).fill(null);

    function textArg(ptr, len) {
        const source = u8, end = ptr + len;
        let i = ptr, h = len;
        for (; i < end; i++) {
            const b = source[i];
            if (b === 0 || b >= 0x80) break;
            h = Math.imul(h ^ b, 16777619);
        }
        if (i < end) {
            if (source[i] === 0) return null;
            const raw = source.subarray(ptr, end);
            return isText(raw) ? utf8Decode(raw) : null;
        }
        if (len > STRING_CACHE_MAX) {
            const raw = source.subarray(ptr, end);
            return (len <= 8192) ? String.fromCharCode.apply(null, raw) : utf8Decode(raw);
        }
        const slot = (h >>> 0) & (STRING_CACHE_SLOTS - 1);
        const known = cachedBytes[slot];
        if (known !== null && known.length === len) {
            let k = 0;
            while (k < len && known[k] === source[ptr + k]) k++;
            if (k === len) return cachedTexts[slot];
        }
        const raw = source.subarray(ptr, end);
        const text = String.fromCharCode.apply(null, raw);
        cachedBytes[slot] = raw.slice();
        cachedTexts[slot] = text;
        return text;
    }

    const hexHash = (hi, lo) => ((BigInt(hi >>> 0) << 32n) | BigInt(lo >>> 0)).toString(16);

    // The arguments of the native being called, reused from call to call.
    const callArgs = new Array(MAX_ARGS + 1).fill(undefined);

    // A direct call for each argument count: apply, with an array made at
    // each call, is several times slower.
    function callNative(hi, lo, n) {
        const f = invokeNativeByHash, a = callArgs;
        switch (n) {
            case 0: return f(hi, lo);
            case 1: return f(hi, lo, a[0]);
            case 2: return f(hi, lo, a[0], a[1]);
            case 3: return f(hi, lo, a[0], a[1], a[2]);
            case 4: return f(hi, lo, a[0], a[1], a[2], a[3]);
            case 5: return f(hi, lo, a[0], a[1], a[2], a[3], a[4]);
            case 6: return f(hi, lo, a[0], a[1], a[2], a[3], a[4], a[5]);
            case 7: return f(hi, lo, a[0], a[1], a[2], a[3], a[4], a[5], a[6]);
            case 8: return f(hi, lo, a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
            case 9: return f(hi, lo, a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8]);
            case 10: return f(hi, lo, a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9]);
            case 11: return f(hi, lo, a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10]);
            case 12: return f(hi, lo, a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11]);
            case 13: return f(hi, lo, a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12]);
            case 14: return f(hi, lo, a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13]);
            case 15: return f(hi, lo, a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14]);
            case 16: return f(hi, lo, a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13], a[14], a[15]);
            default: return f.apply(null, [hi, lo].concat(a.slice(0, n)));
        }
    }

    function writeResult(out, at, kind, value) {
        let len = 0;
        switch (kind) {
            case KIND_INT:
                out.setInt32(at + 8, value === true ? 1 : (value | 0), true);
                break;
            case KIND_LONG:
                out.setBigInt64(at + 8, BigInt(Math.trunc(Number(value) || 0)), true);
                break;
            case KIND_FLOAT:
                out.setFloat32(at + 8, Number(value) || 0, true);
                break;
            case KIND_VECTOR3: {
                const v = value || [0, 0, 0];
                out.setFloat32(at + 8, v[0] || 0, true);
                out.setFloat32(at + 12, v[1] || 0, true);
                out.setFloat32(at + 16, v[2] || 0, true);
                break;
            }
            case KIND_STRING:
                if (value === null || value === undefined) {
                    len = 0xffffffff;
                } else {
                    len = setReturnText(String(value));
                }
                break;
            case KIND_OBJECT:
                len = setReturn(pack(value));
                break;
        }
        out.setUint32(at, kind, true);
        out.setUint32(at + 4, len, true);
    }

    function invoke(hi, lo, argsPtr, nargs, retKind, outPtr) {
        if (nargs < 0 || nargs > MAX_ARGS) return setError(ERR_ARGS, `invoke: ${nargs} arguments`);
        if (retKind < KIND_VOID || retKind > KIND_OBJECT) return setError(ERR_TYPE, `invoke: unknown result kind ${retKind}`);
        if (!inBounds(argsPtr, nargs * 16)) return setError(ERR_BOUNDS, 'invoke: arguments outside guest memory');

        const data = dv;
        const args = callArgs;
        // The kinds of the out-params, in a local: the native may call into
        // the script, which calls other natives.
        let outKinds = null;

        for (let i = 0; i < nargs; i++) {
            const at = argsPtr + i * 16;
            const tag = data.getUint32(at, true);

            switch (tag) {
                case TAG_INT:
                    // Exact below 2^53, as a JS number.
                    args[i] = data.getInt32(at + 12, true) * 4294967296 + data.getUint32(at + 8, true);
                    break;
                case TAG_FLOAT:
                    args[i] = floatArg(data.getFloat32(at + 8, true));
                    break;
                case TAG_STRING: {
                    const len = data.getUint32(at + 4, true);
                    const ptr = data.getUint32(at + 8, true);
                    if (ptr + len > memorySize) {
                        args.fill(undefined, 0, i);
                        return setError(ERR_BOUNDS, 'invoke: string outside guest memory');
                    }
                    const text = textArg(ptr, len);
                    if (text !== null) {
                        args[i] = text;
                    } else {
                        // Binary data, such as an event payload, goes as a
                        // buffer, as in JS. Its own buffer, with a NUL: the
                        // runtime pushes the whole buffer.
                        const copy = new Uint8Array(len + 1);
                        copy.set(u8.subarray(ptr, ptr + len));
                        args[i] = copy;
                    }
                    break;
                }
                case TAG_OUT_INT:
                    args[i] = Citizen.pointerValueIntInitialized(data.getInt32(at + 8, true));
                    (outKinds || (outKinds = [])).push(KIND_INT);
                    break;
                case TAG_OUT_FLOAT:
                    args[i] = Citizen.pointerValueFloatInitialized(data.getFloat32(at + 8, true));
                    (outKinds || (outKinds = [])).push(KIND_FLOAT);
                    break;
                case TAG_OUT_VECTOR:
                    args[i] = Citizen.pointerValueVector();
                    (outKinds || (outKinds = [])).push(KIND_VECTOR3);
                    break;
                default:
                    args.fill(undefined, 0, i);
                    return setError(ERR_ARGS, `invoke: unknown argument tag ${tag}`);
            }
        }

        const outs = outKinds === null ? 0 : outKinds.length;
        const count = outs + (retKind === KIND_VOID ? 0 : 1);
        let n = nargs;
        if (outs > MAX_OUTS) {
            args.fill(undefined, 0, n);
            return setError(ERR_ARGS, `invoke: ${outs} out-params`);
        }
        if (!inBounds(outPtr, count * 24)) {
            args.fill(undefined, 0, n);
            return setError(ERR_BOUNDS, 'invoke: results outside guest memory');
        }

        if (retKind !== KIND_VOID) args[n++] = resultMeta[retKind];
        const first = args[0];

        let ret;
        try {
            ret = callNative(hi >>> 0, lo >>> 0, n);
        } catch (e) {
            return setError(ERR_NATIVE, `native 0x${hexHash(hi, lo)}: ${e && e.message ? e.message : e}`);
        } finally {
            // Let go of the arguments: binary data can be large.
            for (let i = 0; i < n; i++) args[i] = undefined;
        }

        if (lo === REGISTER_LO && hi === 0 && typeof first === 'string') {
            listen(first);
        }

        if (count === 0) return OK;

        // The native may have grown the memory, through a call into the script.
        refresh();

        if (outs === 0) {
            writeResult(dv, outPtr, retKind, ret);
            return OK;
        }
        const base = retKind === KIND_VOID ? 0 : 1;
        for (let i = 0; i < count; i++) {
            const kind = i < base ? retKind : outKinds[i - base];
            writeResult(dv, outPtr + i * 24, kind, (count === 1) ? ret : ret[i]);
        }
        return OK;
    }

    // --- calls into the guest ----------------------------------------------------

    // Copies the spans into one block of guest memory for the duration of fn.
    function withSpans(spans, fn) {
        const total = spans.reduce((sum, span) => sum + span.length, 0);
        const ptr = total > 0 ? exports.fivers_alloc(total, 1) : 0;
        if (total > 0 && (ptr === 0 || !inBounds(ptr, total))) {
            throw new Error('fivers_alloc failed');
        }
        const target = bytes();
        const places = [];
        let at = ptr;
        for (const span of spans) {
            target.set(span, at);
            places.push(at, span.length);
            at += span.length;
        }
        try {
            return fn(...places);
        } finally {
            if (total > 0) exports.fivers_free(ptr, total, 1);
        }
    }

    function callGuest(where, fn) {
        if (resultSlots.length >= MAX_DEPTH) {
            printError(where, new Error(`nested guest calls exceed the limit of ${MAX_DEPTH}`));
            return { ok: false };
        }
        resultSlots.push(null);
        try {
            const value = fn();
            return { ok: true, value, slot: resultSlots[resultSlots.length - 1] };
        } catch (e) {
            printError(where, e);
            return { ok: false };
        } finally {
            resultSlots.pop();
            flushOutput();
            if (resultSlots.length === 0) nextTick();
        }
    }

    // The game time of the next tick the module needs, from its export
    // fivers_next_tick: 0 for the next frame, Infinity when nothing waits for
    // time. Ticks before it are skipped, as the Lua scheduler skips sleeping
    // threads; events and references still call the module at any time. A
    // module without the export is ticked every frame.
    let wakeAt = 0;

    // The tick handler is registered with the JS scheduler only while the
    // module waits for time: a module that waits for nothing leaves the
    // scheduler nothing to run each frame, as a JS resource with no ticks or
    // timers. A call into the module that starts a timer or a task puts it
    // back.
    let tickHandler = null;
    let tickHandle = 0;

    function nextTick() {
        if (exports !== null && exports.fivers_next_tick) wakeAt = exports.fivers_next_tick();
        if (tickHandler === null) return;
        if (wakeAt === Infinity) {
            if (tickHandle !== 0) {
                clearTick(tickHandle);
                tickHandle = 0;
            }
        } else if (tickHandle === 0) {
            tickHandle = setTick(tickHandler);
        }
    }

    // Guest functions passed to other runtimes: refs of the JS scheduler,
    // which unpacks the arguments and packs the result. The bridge packs and
    // unpacks them again with its codec, which keeps vectors and refs.
    //
    // The JS runtime counts the holders of each ref and forgets the function
    // when none is left, without telling the module. The module is told
    // instead when V8 collects the function, which only the JS runtime held:
    // it adds a reference when the ref is made and removes it then, as a Lua
    // script removes its reference when its funcref is collected.
    const guestRefRelease = typeof FinalizationRegistry === 'function'
        ? new FinalizationRegistry((idx) => {
            if (exports && exports.fivers_remove_ref) {
                callGuest(`release reference ${idx}`, () => exports.fivers_remove_ref(idx));
            }
        })
        : null;

    function holdGuestRef(idx, fn) {
        // Without FinalizationRegistry the module keeps the function for good.
        if (guestRefRelease && exports.fivers_duplicate_ref && exports.fivers_duplicate_ref(idx) === idx) {
            guestRefRelease.register(fn, idx);
        }
    }

    function callGuestRef(idx, args) {
        const call = callGuest(`call reference ${idx}`, () => withSpans(
            [msgpack_pack(args)],
            (ptr, len) => exports.fivers_call_ref(idx, ptr, len),
        ));
        if (!call.ok) throw new Error(`call reference ${idx} failed`);
        if (call.value !== 0) {
            throw new Error(call.slot ? utf8Decode(call.slot) : 'unknown error');
        }
        if (!call.slot || call.slot.length === 0) return undefined;
        const results = msgpack_unpack(call.slot);
        return Array.isArray(results) ? results[0] : results;
    }

    // --- WASI --------------------------------------------------------------------

    const output = ['', ''];

    let outputPending = false;

    function flushOutput(force) {
        if (!outputPending) return;
        outputPending = false;
        for (let fd = 0; fd < 2; fd++) {
            let text = output[fd];
            let newline;
            while ((newline = text.indexOf('\n')) >= 0) {
                const line = text.slice(0, newline);
                // The console puts each trace on its own line.
                print(fd === 1 ? `^1${line}^7` : line);
                text = text.slice(newline + 1);
            }
            if (force && text.length > 0) {
                print(fd === 1 ? `^1${text}^7` : text);
                text = '';
            }
            output[fd] = text;
            if (text.length > 0) outputPending = true;
        }
    }

    const ERRNO_SUCCESS = 0, ERRNO_BADF = 8, ERRNO_FAULT = 21, ERRNO_NOSYS = 52;

    class Exit extends Error {}

    const hasPerformance = typeof performance === 'object' && typeof performance.now === 'function';
    const monotonicBase = BigInt(Date.now()) * 1000000n;

    const wasi = {
        fd_write(fd, iovs, iovsLen, writtenPtr) {
            if (fd !== 1 && fd !== 2) return ERRNO_BADF;
            const data = view();
            let written = 0;
            const chunks = [];
            for (let i = 0; i < iovsLen; i++) {
                const ptr = data.getUint32(iovs + i * 8, true);
                const len = data.getUint32(iovs + i * 8 + 4, true);
                chunks.push(copyOut(ptr, len));
                written += len;
            }
            const all = new Uint8Array(written);
            let at = 0;
            for (const chunk of chunks) { all.set(chunk, at); at += chunk.length; }
            output[fd - 1] += utf8Decode(all);
            outputPending = true;
            data.setUint32(writtenPtr, written, true);
            return ERRNO_SUCCESS;
        },
        random_get(ptr, len) {
            if (!inBounds(ptr, len)) return ERRNO_FAULT;
            const target = bytes().subarray(ptr, ptr + len);
            // A secure source where the runtime has one; Math.random is not.
            if (typeof crypto !== 'undefined' && crypto.getRandomValues) {
                for (let at = 0; at < len; at += 65536) {
                    crypto.getRandomValues(target.subarray(at, Math.min(at + 65536, len)));
                }
            } else {
                for (let i = 0; i < len; i++) target[i] = (Math.random() * 256) | 0;
            }
            return ERRNO_SUCCESS;
        },
        clock_time_get(id, precision, outPtr) {
            // Real time for every clock: the game timer stands still within
            // a frame.
            const ns = (id !== 0 && hasPerformance)
                ? BigInt(Math.floor(performance.now() * 1e6)) + monotonicBase
                : BigInt(Date.now()) * 1000000n;
            view().setBigUint64(outPtr, ns, true);
            return ERRNO_SUCCESS;
        },
        clock_res_get(id, outPtr) {
            view().setBigUint64(outPtr, 1000000n, true);
            return ERRNO_SUCCESS;
        },
        environ_sizes_get(countPtr, sizePtr) {
            view().setUint32(countPtr, 0, true);
            view().setUint32(sizePtr, 0, true);
            return ERRNO_SUCCESS;
        },
        environ_get() { return ERRNO_SUCCESS; },
        args_sizes_get(countPtr, sizePtr) {
            view().setUint32(countPtr, 0, true);
            view().setUint32(sizePtr, 0, true);
            return ERRNO_SUCCESS;
        },
        args_get() { return ERRNO_SUCCESS; },
        proc_exit(code) {
            throw new Exit(`guest exited with status ${code}`);
        },
    };

    // Any other WASI function fails, as with no preopened directories.
    const wasiImports = new Proxy(wasi, {
        get(target, name) {
            return (name in target) ? target[name] : () => ERRNO_NOSYS;
        },
    });

    // --- the fivers imports --------------------------------------------------------

    function invokeSplit(hi, lo, argsPtr, nargs, retKind, outPtr) {
        // The script's output first, so it comes before what the native prints.
        if (outputPending) flushOutput();
        const status = invoke(hi, lo, argsPtr, nargs, retKind, outPtr);
        if (outputPending) flushOutput();
        return status;
    }

    // The hash of a native is an i64, which V8 turns into a BigInt at each
    // call from wasm to JS. A small wasm module between the script and the
    // bridge takes the call and passes the hash on as two i32 (hi, lo).
    function hashSplitter(target) {
        const leb = (n) => { const out = []; do { let b = n & 127; n >>>= 7; if (n) b |= 128; out.push(b); } while (n); return out; };
        const name = (text) => [text.length, ...Array.from(text, (c) => c.charCodeAt(0))];
        const section = (id, body) => [id, ...leb(body.length), ...body];
        const I32 = 0x7f, I64 = 0x7e, FUNC = 0x60;
        // hi = hash >> 32, lo = hash, then the other parameters as they are.
        const code = [0, 0x20, 0, 0x42, 32, 0x88, 0xa7, 0x20, 0, 0xa7,
            0x20, 1, 0x20, 2, 0x20, 3, 0x20, 4, 0x10, 0, 0x0b];
        const bytes = [0, 0x61, 0x73, 0x6d, 1, 0, 0, 0,
            ...section(1, [2, FUNC, 6, I32, I32, I32, I32, I32, I32, 1, I32, FUNC, 5, I64, I32, I32, I32, I32, 1, I32]),
            ...section(2, [1, ...name('bridge'), ...name('invoke'), 0, 0]),
            ...section(3, [1, 1]),
            ...section(7, [1, ...name('invoke'), 0, 1]),
            ...section(10, [1, ...leb(code.length), ...code])];
        const module = new WebAssembly.Module(Uint8Array.from(bytes));
        return new WebAssembly.Instance(module, { bridge: { invoke: target } }).exports.invoke;
    }

    const fivers = {
        // Without the hash splitter.
        invoke(hash, argsPtr, nargs, retKind, outPtr) {
            const unsigned = BigInt.asUintN(64, hash);
            return invokeSplit(Number(unsigned >> 32n) | 0, Number(unsigned & 0xffffffffn) | 0, argsPtr, nargs, retKind, outPtr);
        },
        ret_read(dst, len) {
            if (!inBounds(dst, len)) return ERR_BOUNDS;
            const count = Math.min(len, returnLength);
            if (count <= 64) {
                const target = u8, source = returnBuffer;
                for (let i = 0; i < count; i++) target[dst + i] = source[i];
            } else {
                u8.set(returnBuffer.subarray(0, count), dst);
            }
            return count;
        },
        ret_set(ptr, len) {
            if (resultSlots.length === 0) return setError(ERR_STATE, 'ret_set called outside a guest export');
            if (!inBounds(ptr, len)) return setError(ERR_BOUNDS, 'ret_set: span outside guest memory');
            resultSlots[resultSlots.length - 1] = copyOut(ptr, len);
            return OK;
        },
        canonicalize_ref(idx) {
            try {
                // A new JS ref each time, as JS scripts make one each time
                // they pass a function: the JS runtime counts who holds it
                // and drops it when the last holder lets go. The module keeps
                // its function while the JS ref lives.
                const fn = (...args) => callGuestRef(idx, args);
                const ref = Citizen.makeRefFunction(fn);
                holdGuestRef(idx, fn);
                return setReturnText(ref);
            } catch (e) {
                return setError(ERR_REF, `canonicalize_ref: ${e && e.message ? e.message : e}`);
            }
        },
        invoke_ref(refPtr, refLen, argsPtr, argsLen) {
            if (!inBounds(refPtr, refLen) || !inBounds(argsPtr, argsLen)) {
                return setError(ERR_BOUNDS, 'invoke_ref: span outside guest memory');
            }
            const ref = utf8Decode(copyOut(refPtr, refLen));
            const args = copyOut(argsPtr, argsLen);
            try {
                let fn = refFunctions.get(ref);
                if (!fn) {
                    fn = Citizen.makeFunctionReference(ref);
                    refFunctions.set(ref, fn);
                }
                const result = fn(args);
                return setReturn((result instanceof Uint8Array) ? result : new Uint8Array(result || []));
            } catch (e) {
                return setError(ERR_REF, `Execution of function reference in script host failed: ${e && e.message ? e.message : e}`);
            }
        },
        tcp_connect() { return setError(ERR_STATE, 'TCP connections are not available on the client'); },
        tcp_read() { return setError(ERR_STATE, 'TCP connections are not available on the client'); },
        tcp_write() { return setError(ERR_STATE, 'TCP connections are not available on the client'); },
        tcp_close() { return setError(ERR_STATE, 'TCP connections are not available on the client'); },
        local_offset(utcSeconds) {
            // Seconds east of UTC at that time, as the host gives them.
            const t = Math.min(Math.max(Number(utcSeconds), 0), 32503680000);
            return -new Date(t * 1000).getTimezoneOffset() * 60;
        },
    };

    // --- typed natives ---------------------------------------------------------------

    // A module may import natives from `fivers_native`, each named by its hash
    // and its signature, `<16 hex digits>:<parameters>><result>`:
    //
    //   parameters  i  an i32: an int, a bool, an entity or a hash
    //               f  an f32
    //               s  a string, as (ptr, len); len -1 is nil
    //               I  an int out-param, given its initial value
    //               F  a float out-param, given its initial value
    //               V  a vector out-param
    //   result      v  nothing
    //               i  an i32
    //               f  an f32
    //               V  a vector, written to the out area
    //               s  a string, written at (dst, cap), the last two parameters
    //
    // A native with out-params, or with a vector result, takes the address of
    // its out area last: the vector result first, then each out-param in
    // order, 4 bytes for an int or a float and 12 for a vector.
    //
    // The bridge makes a JS function for each of these imports, with its
    // types fixed, so a call decodes nothing. A native that fails returns zero
    // and writes its status to the cell whose address the module's export
    // fivers_native_status gives, with the message in the return buffer.
    const SIGNATURE = /^([0-9a-f]{16}):([ifsIFV]*)>([vifVs])$/;
    const NO_VECTOR = [0, 0, 0];
    const MAX_OUT_BUFFERS = 8;
    let statusPtr = 0;

    function nativeFailed(hex, e) {
        const status = setError(ERR_NATIVE, `native 0x${hex.replace(/^0+(?=.)/, '')}: ${e && e.message ? e.message : e}`);
        if (statusPtr !== 0) view().setInt32(statusPtr, status, true);
        return 0;
    }

    function stringArg(ptr, len) {
        if (len < 0) return null;
        refresh();
        if (ptr + len > memorySize) throw new Error('string outside guest memory');
        const text = textArg(ptr, len);
        if (text !== null) return text;
        const copy = new Uint8Array(len + 1);
        copy.set(u8.subarray(ptr, ptr + len));
        return copy;
    }

    // The source of the function of an import, or null for a name that is not
    // a signature.
    //
    // Out-params go to the game in typed arrays of the function, one each, as
    // a pointer: the runtime copies them into its isolated area and back, as
    // it does for Citizen.pointerValue*, with the same sizes (8 bytes for an
    // int or a float, 24 for a vector), so they stay contiguous there. They
    // add no value to the result, so the runtime makes no array of results.
    // The runtime isolates at most 8 such pointers in a call: a native with
    // more out-params uses Citizen.pointerValue*, as the JS natives do.
    //
    // A string result is written at (dst, cap), the last two parameters, when
    // its UTF-8 fits: the import returns its length, or a length above cap
    // when it is in the return buffer instead, or -1 for nil.
    function typedSource(name) {
        const m = SIGNATURE.exec(name);
        if (m === null) return null;
        const hex = m[1], params = m[2], result = m[3];
        const hi = parseInt(hex.slice(0, 8), 16) | 0, lo = parseInt(hex.slice(8), 16) | 0;
        const buffers = params.replace(/[^IFV]/g, '').length <= MAX_OUT_BUFFERS;
        const formals = [], args = [], outs = [];
        let prelude = '', before = '';
        for (let k = 0; k < params.length; k++) {
            const a = `a${k}`, b = `b${k}`;
            const t = params[k];
            switch (t) {
                case 'i': formals.push(a); args.push(a); break;
                case 'f': formals.push(a); args.push(`fa(${a})`); break;
                case 's': formals.push(a, `${a}n`); args.push(`sa(${a}, ${a}n)`); break;
                case 'I': case 'F': case 'V':
                    if (t !== 'V') formals.push(a);
                    if (!buffers) {
                        args.push(t === 'I' ? `C.pointerValueIntInitialized(${a})`
                            : t === 'F' ? `C.pointerValueFloatInitialized(fa(${a}))` : 'C.pointerValueVector()');
                        outs.push([t, null]);
                        break;
                    }
                    args.push(b);
                    outs.push([t, b]);
                    if (t === 'V') {
                        prelude += `const ${b} = new Float32Array(6);\n`;
                        before += `${b}.fill(0);\n`;
                    } else {
                        prelude += `const ${b} = new ${t === 'I' ? 'Int32Array' : 'Float32Array'}(2);\n`;
                        before += `${b}[0] = ${a}; ${b}[1] = 0;\n`;
                    }
                    break;
            }
        }
        const area = outs.length > 0 || result === 'V';
        if (area) formals.push('o');
        if (result === 's') formals.push('dst', 'cap');
        if (result !== 'v') args.push('m');

        // The values of the call: the result and, without buffers, the
        // out-params after it.
        const count = (buffers ? 0 : outs.length) + (result === 'v' ? 0 : 1);
        const value = (i) => (count === 1 ? 'r' : `r[${i}]`);
        const vector = (v, at) => `{ const v = ${v} || Z; d.setFloat32(o + ${at}, v[0] || 0, true); ` +
            `d.setFloat32(o + ${at + 4}, v[1] || 0, true); d.setFloat32(o + ${at + 8}, v[2] || 0, true); }\n`;

        let body = `if (pending()) flush();\n${before}let r;\n` +
            `try { r = f(${hi}, ${lo}${args.length ? ', ' + args.join(', ') : ''}); } catch (e) { return nf('${hex}', e); }\n`;
        let at = 0, index = result === 'v' ? 0 : 1;
        if (area) body += 'const d = view();\n';
        if (result === 'V') { body += vector(value(0), 0); at = 12; }
        for (const [t, b] of outs) {
            if (b === null) {
                const v = value(index++);
                if (t === 'I') body += `d.setInt32(o + ${at}, ${v} === true ? 1 : (${v} | 0), true);\n`;
                else if (t === 'F') body += `d.setFloat32(o + ${at}, +${v} || 0, true);\n`;
                else body += vector(v, at);
            } else if (t === 'I') {
                body += `d.setInt32(o + ${at}, ${b}[0], true);\n`;
            } else if (t === 'F') {
                body += `d.setFloat32(o + ${at}, ${b}[0], true);\n`;
            } else {
                body += `d.setFloat32(o + ${at}, ${b}[0], true); d.setFloat32(o + ${at + 4}, ${b}[2], true); ` +
                    `d.setFloat32(o + ${at + 8}, ${b}[4], true);\n`;
            }
            at += t === 'V' ? 12 : 4;
        }
        const r0 = value(0);
        switch (result) {
            case 'i': body += `return ${r0} === true ? 1 : (${r0} | 0);\n`; break;
            case 'f': body += `return +${r0} || 0;\n`; break;
            case 's': body += `const t = ${r0};\nreturn (t === null || t === undefined) ? -1 : wt(String(t), dst, cap);\n`; break;
        }
        const meta = { v: null, i: KIND_INT, f: KIND_FLOAT, V: KIND_VECTOR3, s: KIND_STRING }[result];
        return { formals, prelude, body, meta };
    }

    // Writes the UTF-8 of a string result at (dst, cap) of guest memory and
    // returns its length; a string that does not fit goes to the return
    // buffer, and the length returned is then above cap.
    function writeGuestText(text, dst, cap) {
        refresh();
        if (dst + cap > memorySize) throw new Error('string result outside guest memory');
        const n = text.length;
        const out = u8;
        if (n <= cap) {
            let i = 0;
            for (; i < n; i++) {
                const c = text.charCodeAt(i);
                if (c >= 0x80) break;
                out[dst + i] = c;
            }
            if (i === n) return n;
        }
        const len = setReturnText(text);
        if (len <= cap) out.set(textBuffer.subarray(0, len), dst);
        return len;
    }

    // The imports of `fivers_native` that the module declares.
    function typedNatives(module) {
        const natives = {};
        for (const entry of WebAssembly.Module.imports(module)) {
            if (entry.module !== 'fivers_native' || entry.kind !== 'function') continue;
            const source = typedSource(entry.name);
            if (source === null) throw new Error(`unknown native import ${entry.name}`);
            const make = new Function('f', 'fa', 'sa', 'C', 'nf', 'view', 'wt', 'm', 'Z', 'pending', 'flush',
                `${source.prelude}return function (${source.formals.join(', ')}) {\n${source.body}};`);
            natives[entry.name] = make(invokeNativeByHash, floatArg, stringArg, Citizen, nativeFailed, view,
                writeGuestText, source.meta === null ? undefined : resultMeta[source.meta], NO_VECTOR,
                () => outputPending, flushOutput);
        }
        return natives;
    }

    // --- start ---------------------------------------------------------------------

    function start() {
        resultMeta[KIND_INT] = Citizen.resultAsInteger();
        resultMeta[KIND_LONG] = Citizen.resultAsLong();
        resultMeta[KIND_FLOAT] = Citizen.resultAsFloat();
        resultMeta[KIND_VECTOR3] = Citizen.resultAsVector();
        resultMeta[KIND_STRING] = Citizen.resultAsString();
        resultMeta[KIND_OBJECT] = Citizen.resultAsObject2();

        const code = new Uint8Array(readbuffer(scriptFile));
        const module = new WebAssembly.Module(code);
        let splitInvoke = null;
        try {
            splitInvoke = hashSplitter(invokeSplit);
        } catch (e) {
            print(`^3${resourceName}: natives are called without the hash splitter (${e && e.message ? e.message : e})^7
`);
        }
        const natives = typedNatives(module);
        const imports = (invoke) => ({
            fivers: invoke ? Object.assign({}, fivers, { invoke }) : fivers,
            fivers_native: natives,
            wasi_snapshot_preview1: wasiImports,
        });
        let instance;
        try {
            instance = new WebAssembly.Instance(module, imports(splitInvoke));
        } catch (e) {
            // A module that declares invoke with another signature.
            if (splitInvoke === null || !(e instanceof WebAssembly.LinkError)) throw e;
            instance = new WebAssembly.Instance(module, imports(null));
        }

        exports = instance.exports;
        memory = exports.memory;
        if (exports.fivers_native_status) statusPtr = exports.fivers_native_status() >>> 0;

        const version = exports.fivers_abi_version();
        const major = version >>> 16, minor = version & 0xffff;
        if (major !== 1 || minor > 1) {
            throw new Error(`the module targets FiveRS ABI ${major}.${minor}, this bridge supports 1.1`);
        }

        // The runtime takes its tick, event and ref routines only once, and
        // the JS scheduler has taken them: the bridge goes through its hooks.
        tickHandler = () => {
            if (wakeAt === Infinity || (wakeAt > 0 && GetGameTimer() < wakeAt)) return;
            callGuest('fivers_on_tick', () => exports.fivers_on_tick());
        };
        tickHandle = setTick(tickHandler);

        if (exports._initialize) {
            const init = callGuest('_initialize', () => exports._initialize());
            if (!init.ok) return;
        }

        callGuest('fivers_main', () => exports.fivers_main());
    }

    try {
        start();
    } catch (e) {
        printError(`loading ${scriptFile}`, e);
    }
})();
