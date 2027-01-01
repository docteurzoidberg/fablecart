// Browser host shared by every page: wires a cartridge to the core.
// The core, the cartridge and its libraries are WebAssembly modules with separate memories.

const ABI = "console_v0";
const STATE_GLOBAL = "__state_global_";
const POINTS = "__points";
/** Value of this global when the game was stopped because its work never ended. */
const FROZEN = -(2n ** 63n);
const PAGE = 65536;
const MAX_TRANSFER = 128 * 1024;
const DIRECT = [
  "clear", "set_color", "rect", "button", "button_pressed", "mouse", "capture_mouse", "show_cursor", "frame", "random",
  "draw_to", "plane_off", "plane_bitmap", "plane_tiles", "set_tile", "tile", "scroll", "scroll_line", "transform", "floor",
  "sprite_full", "plane_colors", "image_size", "model_size", "texture", "tune_sound", "stop_sound", "stop_music",
];
const MAX_SOUND_FILE = 8 * 1024 * 1024;
// Left and right values in the sound of one frame.
const SOUND_VALUES = 800 * 2;
export const WIDTH = 320;
export const HEIGHT = 240;

// Same numbers as `Device` in core/src/player.rs.
export const DEVICES = { gamepad: 0, keyboard: 1, xbox: 2, playstation: 3, playstation5: 4, nintendo: 5 };

/** `cart.txt` of a cartridge, as an object. The build tool checked it. */
function readCard(module) {
  const file = WebAssembly.Module.customSections(module, "res:cart.txt")[0];
  const lines = file ? new TextDecoder().decode(file).split("\n") : [];
  const pairs = lines.filter((l) => l.includes("=") && !l.trim().startsWith("#")).map((l) => [l.slice(0, l.indexOf("=")).trim(), l.slice(l.indexOf("=") + 1).trim()]);
  const card = Object.fromEntries(pairs);
  return { ...card, players: Number(card.players ?? 1), mouse: card.mouse === "yes", debug: card.debug === "yes", icon: WebAssembly.Module.customSections(module, "res:*icon.png")[0] };
}

/** Version of the console that made a cartridge, for the message of one that does not start. */
export async function madeWith(cartBytes) {
  const module = await WebAssembly.compile(cartBytes).catch(() => undefined);
  const file = module && WebAssembly.Module.customSections(module, "res:*console")[0];
  const version = file && new TextDecoder().decode(file);
  return /^\d+\.\d+\.\d+$/.test(version) ? version : undefined;
}

const FULL = "the console has no memory left for this game: its files, its pictures and its saved state are too large together";

/** `onSave` receives what the game keeps for its player. Without `counted`, the work of the game is not counted. */
export async function loadConsole(coreBytes, cartBytes, onLog, onSave = () => {}, counted = true) {
  const core = (await WebAssembly.instantiate(coreBytes)).instance.exports;
  // The core stops without a reason when its memory is full: only this tells why.
  const explained = (call) => (...args) => {
    try {
      return call(...args);
    } catch (error) {
      throw core.memory_full() ? new Error(FULL) : error;
    }
  };
  // Reads the answer of the core, or throws its message. `fill` hands blocks to it.
  const answer = (length) => {
    const bytes = new Uint8Array(core.memory.buffer, core.buffer_ptr(), Math.abs(length)).slice();
    if (length < 0) throw new Error(new TextDecoder().decode(bytes));
    return bytes;
  };
  const fill = explained((parts) => {
    const size = parts.reduce((sum, part) => sum + part.byteLength, 0);
    let at = core.buffer_reserve(size);
    for (const part of parts) {
      new Uint8Array(core.memory.buffer, at, part.byteLength).set(new Uint8Array(part.buffer ?? part, part.byteOffset ?? 0, part.byteLength));
      at += part.byteLength;
    }
  });

  fill([cartBytes]);
  const count = explained(core.prepare_cart)(counted ? 1 : 0);
  if (count < 0) answer(count);
  // The libraries, then the cartridge.
  const modules = [];
  for (let index = 0; index < count; index++) {
    const name = new TextDecoder().decode(answer(explained(core.module_name)(index)));
    const module = await WebAssembly.compile(answer(explained(core.module_wasm)(index)));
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
    const push = (ptr, len, at = 0) => {
      new Uint8Array(core.memory.buffer, core.transfer_ptr() + at, len >>> 0).set(block(ptr, len, MAX_TRANSFER - at));
      return len;
    };
    // Copies at most `len` bytes of what the core left in `transfer`.
    const pull = (size, ptr, len) => {
      const count = Math.min(size, len >>> 0);
      block(ptr, count).set(new Uint8Array(core.memory.buffer, core.transfer_ptr(), count));
      return count;
    };
    const readText = (ptr, len) => new TextDecoder().decode(block(ptr, len));
    // The browser copies the whole file each time it is asked for: once is enough.
    const files = new Map();
    const resource = (ptr, len) => {
      const name = readText(ptr, len);
      if (!files.has(name)) files.set(name, WebAssembly.Module.customSections(cart.module, `res:${name}`)[0]);
      return files.get(name);
    };
    return {
      ...Object.fromEntries(DIRECT.map((name) => [name, core[name]])),
      load_image: (id, w, h, ptr, len) => core.load_image_block(id, w, h, push(ptr, len)),
      set_map: (plane, ptr, len) => core.set_map_block(plane, push(ptr, len)),
      draw_pixels: (x, y, w, h, ptr, len) => core.draw_pixels_block(x, y, w, h, push(ptr, len)),
      text: (ptr, len, x, y, color) => core.text_block(push(ptr, len), x, y, color),
      text_full: (ptr, len, x, y, color, font, zoom, colors) => core.text_full_block(push(ptr, len), x, y, color, font, zoom, colors),
      load_sprites: (ptr, len) => core.load_sprites_block(push(ptr, len)),
      unload_sprites: (ptr, len) => core.unload_sprites_block(push(ptr, len)),
      sheet_image: (ptr, len, index) => core.sheet_image_block(push(ptr, len), index),
      animation_image: (ptr, len, since) => core.animation_image_block(push(ptr, len), since),
      cursor: (ptr, len, origin, x, y) => core.cursor_block(push(ptr, len), origin, x, y),
      color_list: (ptr, len) => core.color_list_block(push(ptr, len)),
      font: (ptr, len) => core.font_block(push(ptr, len)),
      use_palette: (ptr, len) => core.use_palette_block(push(ptr, len)),
      mix_palettes: (from, fromLen, to, toLen, part) => {
        push(from, fromLen);
        push(to, toLen, fromLen >>> 0);
        return core.mix_palettes_block(fromLen, toLen, part);
      },
      color: (ptr, len) => core.color_block(push(ptr, len)),
      model: (ptr, len) => core.model_block(push(ptr, len)),
      materials: (ptr, len) => core.materials_block(push(ptr, len)),
      read_model: (model, materials, ptr, len) => {
        const size = core.read_model_block(model, materials);
        return size < 0 ? -1 : pull(size, ptr, len);
      },
      show_map: (plane, ptr, len) => core.show_map_block(plane, push(ptr, len)),
      map_cells: (name, nameLen, letter, ptr, len) => {
        const size = core.map_cells_block(push(name, nameLen), letter);
        if (size >= 0) pull(size, ptr, len);
        return size < 0 ? -1 : size / 2;
      },
      save: (ptr, len) => core.save_block(push(ptr, len)),
      load: (ptr, len) => {
        const size = core.load_block();
        if (size >= 0) pull(size, ptr, len);
        return size;
      },
      language: (ptr, len) => {
        const size = core.language_block();
        pull(size, ptr, len);
        return size;
      },
      button_name: (button, ptr, len) => {
        const size = core.button_name_block(button);
        pull(size, ptr, len);
        return size;
      },
      log: (ptr, len) => core.log_block(push(ptr, len)),
      // For the command without a window: here, nobody reads the values.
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
        core.count_file(count);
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

  // Only what the console gives itself: without `hasOwn`, "constructor" would find the functions of JavaScript behind every object.
  const provides = (provided, from, name) => Object.hasOwn(provided, from) && Object.hasOwn(provided[from], name) && typeof provided[from][name] === "function";
  const checkImports = (module, provided) => {
    for (const { module: from, name, kind } of WebAssembly.Module.imports(module)) {
      if (kind !== "function" || !provides(provided, from, name)) {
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

  const flushSave = () => {
    const len = core.new_save();
    if (len >= 0) onSave(answer(len));
  };

  /** Work of the game, of its libraries and of the console for them since the last call, in points. */
  const takePoints = () => {
    let points = 0n;
    for (const { exports } of modules) {
      if (!exports[POINTS]) continue;
      points += exports[POINTS].value;
      exports[POINTS].value = 0n;
    }
    return Number(points) + core.take_work();
  };

  /** Calls the game, and tells apart one that never ends. */
  const play = (call, place) => {
    try {
      call();
    } catch (error) {
      if (core.memory_full()) throw new Error(FULL);
      // Chromium and Safari, then Firefox.
      if (error instanceof RangeError || error.name === "InternalError") throw new Error(`${place}: too many calls inside each other, a function probably calls itself without end`);
      if (!modules.some(({ exports }) => exports[POINTS]?.value === FROZEN)) throw error;
      fill([new TextEncoder().encode(place)]);
      throw new Error(new TextDecoder().decode(answer(core.frozen_message())));
    }
  };

  const give = (text) => {
    const bytes = new TextEncoder().encode(text);
    new Uint8Array(core.memory.buffer, core.transfer_ptr(), bytes.length).set(bytes);
    return bytes.length;
  };
  /** One name of `DEVICES` for each player: 8 bits each for the core. */
  const hold = (devices) => core.insert_devices(devices.reduce((all, name, player) => (all | (DEVICES[name] << (8 * player))) >>> 0, 0));

  let spent = 0;

  return {
    card: readCard(cart.module),
    /**
     * `save` is what the game kept for this player the last time. `languages` are those that they read, such as "fr-FR,en", and `devices` what each
     * player holds. `seed` is where the random numbers start. A script gives the three itself.
     */
    init(save, { languages, devices, seed } = {}) {
      if (languages !== undefined) core.insert_language(give(languages));
      if (seed !== undefined) core.insert_seed(seed);
      if (devices) hold(devices);
      if (save) {
        fill([save]);
        core.insert_save();
      }
      for (const { exports } of modules) if (exports[POINTS]) exports[POINTS].value = BigInt(-core.more_to_start());
      play(() => cart.exports.init(), "init");
      flushLog();
      flushSave();
      // Loading has no frame to make longer.
      takePoints();
    },
    /**
     * `buttons` holds players 1 and 2, then 3 and 4: 16 bits each. `mouse` has x and y in pixels of the console, the
     * movement dx and dy, and `held` when the page holds the mouse. Without it, nothing moves.
     * `devices` tells what each player holds, for the names of the buttons.
     * The frame then lasts for `waiting()` more turns.
     */
    frame([first, second], mouse, devices) {
      if (devices) hold(devices);
      if (mouse) core.insert_mouse(mouse.x, mouse.y, mouse.dx, mouse.dy, mouse.held ? 1 : 0);
      core.begin_frame(first, second);
      const frame = core.frame();
      play(() => cart.exports.update(), `update, frame ${frame}`);
      core.finish_frame();
      spent = takePoints();
      // Without the count, the rest would look like the whole.
      core.settle(counted ? spent : 0);
      flushLog();
      flushSave();
    },
    /** Turns to pass with `wait` before the next frame: its work was too much for one, or the game has 30 frames a second. */
    waiting: () => core.waiting(),
    /** One turn without the game: only the sound goes on. */
    wait: () => core.wait_turn(),
    /** Work of the last frame, in points. */
    get points() {
      return spent;
    },
    /** Points of a load of 100 percent in one frame. */
    get fullLoad() {
      return core.full_load();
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
      return answer(explained(core.save_state)());
    },
    /** Memory can only grow, so the state goes into fresh instances. */
    async load(file) {
      await instantiate();
      fill([file]);
      const state = answer(explained(core.load_state)());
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
    /** Before `init`, which finds the language and the devices of the script. */
    loadScript(text) {
      if (!core.load_script(give(text))) throw new Error("invalid input script");
      core.insert_script(0);
    },
    /** The language that the game was given, empty when its card has none. */
    get language() {
      return new TextDecoder().decode(new Uint8Array(core.memory.buffer, core.transfer_ptr(), core.chosen_language()).slice());
    },
    /** The game asks to hold the mouse. */
    wantsMouse: () => core.wants_mouse() !== 0,
    /** Plays the current frame with the inputs of the script. */
    scriptFrame() {
      core.insert_script(core.frame());
      this.frame(this.scriptButtons(core.frame()));
    },
    scriptButtons: (frame) => [core.script_buttons(frame, 0) >>> 0, core.script_buttons(frame, 1) >>> 0],
  };
}
