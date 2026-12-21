// Bundler probe (smoke/compat.sh bundlers): webpack with node-loader for .node files.
module.exports = {
  mode: "production",
  target: "node22",
  entry: "./smoke.mjs",
  experiments: { outputModule: true },
  output: { path: __dirname + "/out/webpack", filename: "smoke.mjs", module: true, chunkFormat: "module" },
  module: { rules: [{ test: /\.node$/, loader: "node-loader" }] },
};
