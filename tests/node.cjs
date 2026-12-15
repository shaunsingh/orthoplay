// Present the same globals as JavaScriptCore, without Node's CommonJS bindings.
const fs = require("node:fs");
const vm = require("node:vm");
const [test, ...args] = process.argv.slice(2);
const context = vm.createContext({ print: console.log, arguments: args, load, setTimeout });
function load(filename) {
  return vm.runInContext(fs.readFileSync(filename, "utf8"), context, { filename });
}
process.exitCode = 1;
load(test).then((passed) => {
  if (passed) process.exitCode = 0;
});
