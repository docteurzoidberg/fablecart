// Functions of the library that take names or options, for scripts: the library itself only takes numbers.
// The build tool adds the others by itself.
import { libraryFunction, materialsNumber, modelNumber } from "cart-sdk";

const model = libraryFunction("voxel.drawModel");
const image = libraryFunction("voxel.drawModelImage");

function pose({ size = 1, angle = 0, pitch = 0, roll = 0, flash = 0 }) {
  return [size, angle, pitch, roll, flash];
}

export function drawModel(name, x, y, z, options = {}) {
  model(modelNumber(name), materialsNumber(options.materials), x, y, z, ...pose(options));
}

export function drawModelImage(number, layers, x, y, z, options = {}) {
  image(number, layers, x, y, z, ...pose(options));
}
