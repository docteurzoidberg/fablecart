// Browser host shared by every page: wires a cartridge to the core.
// Both are WebAssembly modules with separate memories.

const ABI = "console_v0";
const MAX_TRANSFER = 64 * 1024;
const DIRECT = ["clear", "set_color", "rect", "sprite", "button", "button_pressed", "frame", "random"];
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
  abi.load_sprite = (id, w, h, ptr, len) => core.load_sprite_block(id, w, h, push(ptr, len));
  abi.text = (ptr, len, x, y, color) => core.text_block(push(ptr, len), x, y, color);
  abi.log = (ptr, len) => core.log_block(push(ptr, len));

  const module = await WebAssembly.compile(cartBytes);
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
  const cart = (await WebAssembly.instantiate(module, { [ABI]: abi })).exports;
  for (const name of ["init", "update"]) {
    if (typeof cart[name] !== "function") throw new Error(`the cartridge does not export "${name}"`);
  }
  cartMemory = cart.memory;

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
    loadScript(text) {
      const bytes = new TextEncoder().encode(text);
      new Uint8Array(core.memory.buffer, core.transfer_ptr(), bytes.length).set(bytes);
      if (!core.load_script(bytes.length)) throw new Error("invalid input script");
    },
    scriptButtons: (frame) => core.script_buttons(frame) >>> 0,
  };
}
