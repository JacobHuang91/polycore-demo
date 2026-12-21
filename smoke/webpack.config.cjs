// Bundler probe (smoke/compat.sh bundlers): webpack with node-loader for .node files.
// ENTRY and OUT pick the entry file and the output folder.
module.exports = {
  mode: "production",
  target: "node22",
  entry: process.env.ENTRY || "./smoke.mjs",
  experiments: { outputModule: true },
  output: { path: __dirname + "/" + (process.env.OUT || "out/webpack"), filename: "app.mjs", module: true, chunkFormat: "module" },
  module: { rules: [{ test: /\.node$/, loader: "node-loader" }] },
};
