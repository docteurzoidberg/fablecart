// Browser host shared by every page: wires a cartridge to the core.
// The core, the cartridge and its libraries are WebAssembly modules with separate memories.

const ABI = "console_v0";
const STATE_GLOBAL = "__state_global_";
const PAGE = 65536;
const MAX_TRANSFER = 128 * 1024;
const DIRECT = [
  "clear", "set_color", "rect", "sprite", "button", "button_pressed", "frame", "random",
  "sprite_ex", "draw_to", "plane_off", "plane_bitmap", "plane_tiles", "set_tile", "tile", "scroll", "scroll_line", "transform", "floor",
  "image_size", "tune_sound", "stop_sound", "stop_music",
];
const MAX_SOUND_FILE = 8 * 1024 * 1024;
// Left and right values in the sound of one frame.
const SOUND_VALUES = 800 * 2;
export const WIDTH = 320;
export const HEIGHT = 240;

export async function loadConsole(coreBytes, cartBytes, onLog) {
  const core = (await WebAssembly.instantiate(coreBytes)).instance.exports;
  // Reads the answer of the core, or throws its message. `fill` hands blocks to it.
  const answer = (length) => {
    const bytes = new Uint8Array(core.memory.buffer, core.buffer_ptr(), Math.abs(length)).slice();
    if (length < 0) throw new Error(new TextDecoder().decode(bytes));
    return bytes;
  };
  const fill = (parts) => {
    const size = parts.reduce((sum, part) => sum + part.byteLength, 0);
    let at = core.buffer_reserve(size);
    for (const part of parts) {
      new Uint8Array(core.memory.buffer, at, part.byteLength).set(new Uint8Array(part.buffer ?? part, part.byteOffset ?? 0, part.byteLength));
      at += part.byteLength;
    }
  };

  fill([cartBytes]);
  const count = core.prepare_cart();
  if (count < 0) answer(count);
  // The libraries, then the cartridge.
  const modules = [];
  for (let index = 0; index < count; index++) {
    const name = new TextDecoder().decode(answer(core.module_name(index)));
    const module = await WebAssembly.compile(answer(core.module_wasm(index)));
    const exported = WebAssembly.Module.exports(module);
    const globals = exported.map((e) => e.name).filter((n) => n.startsWith(STATE_GLOBAL));
    modules.push({
      name,
      module,
      globals,
      // WebAssembly.Global does not tell its type in every browser: the core knows it.
      globalTypes: globals.map((_, i) => core.global_type(index, i)),
      functions: exported.filter((e) => e.kind === "function").map((e) => e.name),
    });
  }
  const cart = modules.at(-1);
  const libraries = modules.slice(0, -1);
  const libraryFunctions = libraries.flatMap((library) => library.functions.map((name) => ({ library, name })));

  // The console functions, as seen by one module: blocks are in its own memory.
  const abiFor = (part) => {
    const block = (ptr, len, limit = MAX_TRANSFER) => {
      ptr >>>= 0;
      len >>>= 0;
      if (len > limit) throw new Error(`block of ${len} bytes, the limit is ${limit}`);
      const { buffer } = part.exports.memory;
      if (ptr + len > buffer.byteLength) throw new Error("block outside of cartridge memory");
      return new Uint8Array(buffer, ptr, len);
    };
    const push = (ptr, len) => {
      new Uint8Array(core.memory.buffer, core.transfer_ptr(), len >>> 0).set(block(ptr, len));
      return len;
    };
    // Copies at most `len` bytes of what the core left in `transfer`.
    const pull = (size, ptr, len) => {
      const count = Math.min(size, len >>> 0);
      block(ptr, count).set(new Uint8Array(core.memory.buffer, core.transfer_ptr(), count));
      return count;
    };
    const readText = (ptr, len) => new TextDecoder().decode(block(ptr, len));
    const resource = (ptr, len) => WebAssembly.Module.customSections(cart.module, `res:${readText(ptr, len)}`)[0];
    return {
      ...Object.fromEntries(DIRECT.map((name) => [name, core[name]])),
      load_image: (id, w, h, ptr, len) => core.load_image_block(id, w, h, push(ptr, len)),
      set_map: (plane, ptr, len) => core.set_map_block(plane, push(ptr, len)),
      draw_pixels: (x, y, w, h, ptr, len) => core.draw_pixels_block(x, y, w, h, push(ptr, len)),
      text: (ptr, len, x, y, color) => core.text_block(push(ptr, len), x, y, color),
      log: (ptr, len) => core.log_block(push(ptr, len)),
      // For the headless host: here, nobody reads the values.
      watch: () => {},
      fail: (ptr, len) => {
        throw new Error(readText(ptr, len));
      },
      read_image: (image, ptr, len) => {
        const size = core.read_image_block(image);
        return size < 0 ? -1 : pull(size, ptr, len);
      },
      load_sounds: (ptr, len) => core.load_sounds_block(push(ptr, len)),
      load_wav: (sample, ptr, len) => {
        fill([block(ptr, len, MAX_SOUND_FILE)]);
        return core.load_wav_block(sample);
      },
      load_sample: (sample, rate, ptr, len) => {
        fill([block(ptr, len, MAX_SOUND_FILE)]);
        return core.load_sample_block(sample, rate);
      },
      play_sound: (ptr, len, note, volume, pan) => core.play_sound_block(push(ptr, len), note, volume, pan),
      play_music: (ptr, len, looped) => core.play_music_block(push(ptr, len), looped),
      last_error: (ptr, len) => pull(core.last_error_block(), ptr, len),
      resource_size: (name, nameLen) => resource(name, nameLen)?.byteLength ?? -1,
      resource_read: (name, nameLen, ptr, len) => {
        const file = resource(name, nameLen);
        if (!file) return -1;
        const count = Math.min(file.byteLength, len >>> 0);
        new Uint8Array(part.exports.memory.buffer, ptr >>> 0, count).set(new Uint8Array(file, 0, count));
        return count;
      },
      library_function: (name, nameLen) => {
        const wanted = readText(name, nameLen);
        return libraryFunctions.findIndex((f) => `${f.library.name}.${f.name}` === wanted);
      },
      library_call: (index, ptr, count) => {
        const found = libraryFunctions[index];
        if (!found) throw new Error("unknown library function");
        const call = found.library.exports[found.name];
        if (call.length !== count) throw new Error(`a library function needs ${call.length} arguments, got ${count}`);
        const args = new Float64Array(block(ptr, count * 8).slice().buffer);
        return call(...args) ?? 0;
      },
    };
  };

  const checkImports = (module, provided) => {
    for (const { module: from, name, kind } of WebAssembly.Module.imports(module)) {
      if (kind !== "function" || typeof provided[from]?.[name] !== "function") {
        throw new Error(`the cartridge needs "${from}.${name}", which this console does not provide`);
      }
    }
  };
  const instantiate = async () => {
    const linked = {};
    for (const part of modules) {
      // Libraries only see the console.
      const imports = { ...(part === cart ? linked : {}), [ABI]: abiFor(part) };
      checkImports(part.module, imports);
      part.exports = (await WebAssembly.instantiate(part.module, imports)).exports;
      if (!part.exports.memory) throw new Error("the cartridge or a library does not export its memory");
      linked[part.name] = part.exports;
    }
    for (const name of ["init", "update"]) {
      if (typeof cart.exports[name] !== "function") throw new Error(`the cartridge does not export "${name}"`);
    }
  };
  await instantiate();

  const encodeGlobal = (view, at, type, value) => {
    if (type === 0) view.setInt32(at, value, true);
    else if (type === 1) view.setBigInt64(at, value, true);
    else if (type === 2) view.setFloat32(at, value, true);
    else view.setFloat64(at, value, true);
  };
  const decodeGlobal = (view, at, type) =>
    [() => view.getInt32(at, true), () => view.getBigInt64(at, true), () => view.getFloat32(at, true), () => view.getFloat64(at, true)][type]();

  const flushLog = () => {
    const len = core.take_log();
    if (len > 0) onLog(new TextDecoder().decode(new Uint8Array(core.memory.buffer, core.transfer_ptr(), len).slice()));
  };

  return {
    init() {
      cart.exports.init();
      flushLog();
    },
    frame(buttons) {
      core.begin_frame(buttons);
      cart.exports.update();
      core.end_frame();
      flushLog();
    },
    hash: () => BigInt.asUintN(64, core.frame_hash()).toString(16).padStart(16, "0"),
    pixels: () => new Uint8ClampedArray(core.memory.buffer, core.render_rgba(), WIDTH * HEIGHT * 4).slice(),
    /** The sound of the last frame: left and right, 16 bits, one after the other. */
    sound: () => new Int16Array(core.memory.buffer, core.sound_ptr(), SOUND_VALUES).slice(),
    get frameNumber() {
      return core.frame();
    },
    /** Returns the state as a file that any host can load. */
    save() {
      fill(modules.flatMap(({ exports, globals, globalTypes }) => {
        const head = new Uint8Array(4 + globals.length * 8);
        const view = new DataView(head.buffer);
        view.setUint32(0, exports.memory.buffer.byteLength, true);
        globals.forEach((name, i) => encodeGlobal(view, 4 + i * 8, globalTypes[i], exports[name].value));
        return [head, exports.memory.buffer];
      }));
      return answer(core.save_state());
    },
    /** Memory can only grow, so the state goes into fresh instances. */
    async load(file) {
      await instantiate();
      fill([file]);
      const state = answer(core.load_state());
      const view = new DataView(state.buffer);
      let at = 0;
      for (const { exports, globals, globalTypes } of modules) {
        const size = view.getUint32(at, true);
        at += 4;
        globals.forEach((name, i) => (exports[name].value = decodeGlobal(view, at + i * 8, globalTypes[i])));
        at += globals.length * 8;
        const missing = (size - exports.memory.buffer.byteLength) / PAGE;
        if (missing > 0) exports.memory.grow(missing);
        new Uint8Array(exports.memory.buffer).set(state.subarray(at, at + size));
        at += size;
      }
    },
    loadScript(text) {
      const bytes = new TextEncoder().encode(text);
      new Uint8Array(core.memory.buffer, core.transfer_ptr(), bytes.length).set(bytes);
      if (!core.load_script(bytes.length)) throw new Error("invalid input script");
    },
    scriptButtons: (frame) => core.script_buttons(frame) >>> 0,
  };
}
