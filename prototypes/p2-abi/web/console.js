// Browser host shared by every page: wires a cartridge to the core.
// Both are WebAssembly modules with separate memories.

const ABI = "console_v0";
const STATE_GLOBAL = "__state_global_";
const PAGE = 65536;
const MAX_TRANSFER = 64 * 1024;
const DIRECT = [
  "clear", "set_color", "rect", "sprite", "button", "button_pressed", "frame", "random",
  "sprite_ex", "draw_to", "plane_off", "plane_bitmap", "plane_tiles", "set_tile", "tile", "scroll", "scroll_line", "transform", "floor",
];
export const WIDTH = 320;
export const HEIGHT = 240;

export async function loadConsole(coreBytes, cartBytes, onLog) {
  const core = (await WebAssembly.instantiate(coreBytes)).instance.exports;
  let cartMemory;

  // Copies a block from cartridge memory to the core. Throws when out of bounds.
  const push = (ptr, len) => {
    ptr >>>= 0;
    len >>>= 0;
    if (len > MAX_TRANSFER) throw new Error(`block of ${len} bytes, the limit is ${MAX_TRANSFER}`);
    if (ptr + len > cartMemory.buffer.byteLength) throw new Error("block outside of cartridge memory");
    new Uint8Array(core.memory.buffer, core.transfer_ptr(), len).set(new Uint8Array(cartMemory.buffer, ptr, len));
    return len;
  };

  const abi = Object.fromEntries(DIRECT.map((name) => [name, core[name]]));
  abi.load_image = (id, w, h, ptr, len) => core.load_image_block(id, w, h, push(ptr, len));
  abi.set_map = (plane, ptr, len) => core.set_map_block(plane, push(ptr, len));
  abi.text = (ptr, len, x, y, color) => core.text_block(push(ptr, len), x, y, color);
  abi.log = (ptr, len) => core.log_block(push(ptr, len));

  // Hands a block to the core and returns its answer. Throws the core's own message.
  const exchange = (parts, call) => {
    const size = parts.reduce((sum, part) => sum + part.byteLength, 0);
    let at = core.buffer_reserve(size);
    for (const part of parts) {
      new Uint8Array(core.memory.buffer, at, part.byteLength).set(new Uint8Array(part.buffer ?? part, part.byteOffset ?? 0, part.byteLength));
      at += part.byteLength;
    }
    const length = call();
    const answer = new Uint8Array(core.memory.buffer, core.buffer_ptr(), Math.abs(length)).slice();
    if (length < 0) throw new Error(new TextDecoder().decode(answer));
    return answer;
  };

  const module = await WebAssembly.compile(exchange([cartBytes], core.prepare_cart));
  const readText = (ptr, len) => new TextDecoder().decode(new Uint8Array(cartMemory.buffer, ptr >>> 0, len >>> 0));
  const resource = (ptr, len) => WebAssembly.Module.customSections(module, `res:${readText(ptr, len)}`)[0];
  abi.fail = (ptr, len) => {
    throw new Error(readText(ptr, len));
  };
  abi.resource_size = (name, nameLen) => resource(name, nameLen)?.byteLength ?? -1;
  abi.resource_read = (name, nameLen, ptr, len) => {
    const file = resource(name, nameLen);
    if (!file) return -1;
    const count = Math.min(file.byteLength, len >>> 0);
    new Uint8Array(cartMemory.buffer, ptr >>> 0, count).set(new Uint8Array(file, 0, count));
    return count;
  };
  for (const { module: from, name, kind } of WebAssembly.Module.imports(module)) {
    if (from !== ABI || kind !== "function" || !(name in abi)) {
      throw new Error(`the cartridge needs "${from}.${name}", which this console does not provide`);
    }
  }
  const globalNames = WebAssembly.Module.exports(module).map((e) => e.name).filter((n) => n.startsWith(STATE_GLOBAL));
  let cart;
  const instantiate = async () => {
    cart = (await WebAssembly.instantiate(module, { [ABI]: abi })).exports;
    for (const name of ["init", "update"]) {
      if (typeof cart[name] !== "function") throw new Error(`the cartridge does not export "${name}"`);
    }
    if (!cart.memory) throw new Error("the cartridge does not export its memory");
    cartMemory = cart.memory;
  };
  await instantiate();

  // WebAssembly.Global does not tell its type in every browser: the core knows it.
  const globalTypes = Array.from(globalNames, (_, index) => core.global_type(index));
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
      cart.init();
      flushLog();
    },
    frame(buttons) {
      core.begin_frame(buttons);
      cart.update();
      core.end_frame();
      flushLog();
    },
    hash: () => BigInt.asUintN(64, core.frame_hash()).toString(16).padStart(16, "0"),
    pixels: () => new Uint8ClampedArray(core.memory.buffer, core.render_rgba(), WIDTH * HEIGHT * 4).slice(),
    get frameNumber() {
      return core.frame();
    },
    /** Returns the state as a file that any host can load. */
    save() {
      const globals = new Uint8Array(globalNames.length * 8);
      const view = new DataView(globals.buffer);
      globalNames.forEach((name, i) => encodeGlobal(view, i * 8, globalTypes[i], cart[name].value));
      return exchange([globals, cartMemory.buffer], () => core.save_state(globalNames.length));
    },
    /** Memory can only grow, so the state goes into a fresh instance. */
    async load(file) {
      await instantiate();
      const state = exchange([file], core.load_state);
      const head = globalNames.length * 8;
      const view = new DataView(state.buffer);
      const missing = (state.byteLength - head - cartMemory.buffer.byteLength) / PAGE;
      if (missing > 0) cartMemory.grow(missing);
      new Uint8Array(cartMemory.buffer).set(state.subarray(head));
      globalNames.forEach((name, i) => (cart[name].value = decodeGlobal(view, i * 8, globalTypes[i])));
    },
    loadScript(text) {
      const bytes = new TextEncoder().encode(text);
      new Uint8Array(core.memory.buffer, core.transfer_ptr(), bytes.length).set(bytes);
      if (!core.load_script(bytes.length)) throw new Error("invalid input script");
    },
    scriptButtons: (frame) => core.script_buttons(frame) >>> 0,
  };
}
