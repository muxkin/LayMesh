// Run in an isolated VS Code test workspace copied from examples/typst.
const vscode = require('vscode');
const assert = require('assert/strict');
const fs = require('fs');
const path = require('path');
const delay = ms => new Promise(resolve => setTimeout(resolve, ms));
async function waitFor(check) {
  for (let attempt = 0; attempt < 200; ++attempt) {
    if (check()) return;
    await delay(100);
  }
  throw new Error('Timed out waiting for ' + check);
}

exports.run = async () => {
  const root = vscode.workspace.workspaceFolders[0].uri.fsPath;
  const file = name => path.join(root, name);
  assert.equal(fs.existsSync(file('.test-workspace')), true, 'Use an isolated copy of examples/typst');
  const run = name => vscode.commands.executeCommand('laymesh.typst' + name);
  const doc = await vscode.workspace.openTextDocument(file('main.typ'));
  await vscode.window.showTextDocument(doc);
  await vscode.extensions.getExtension('Hyacine.laymesh-language').activate();
  const bars = file('figs/lay_cache_bars.pdf');
  const curve = file('figs/lay_cache_curve.pdf');
  const csv = file('figs/assets/counts.csv');
  await waitFor(() => fs.existsSync(curve) && fs.existsSync(bars));
  const initial = fs.statSync(bars).mtimeMs;
  const other = fs.statSync(curve).mtimeMs;
  fs.writeFileSync(csv, fs.readFileSync(csv, 'utf8').replace(',20,', ',16,'));
  await waitFor(() => fs.statSync(bars).mtimeMs !== initial);
  assert.equal(fs.statSync(curve).mtimeMs, other);
  assert.equal(await run('Build'), true);
  assert(fs.readFileSync(file('main.pdf')).subarray(0, 5).equals(Buffer.from('%PDF-')));
  fs.unlinkSync(bars);
  await waitFor(() => fs.existsSync(bars));
  await run('Stop');
  fs.unlinkSync(bars);
  await delay(500);
  assert(!fs.existsSync(bars));
  assert.equal(await run('Sync'), true);
  assert(fs.existsSync(bars));
  console.log('PASS Typst auto-watch, CSV edit, build, resumed watch, stop and sync');
};
