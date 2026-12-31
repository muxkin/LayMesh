// Native watch processes belong to open Typst entry points, not to the editor preview.
const vscode = require('vscode');
const {spawn} = require('child_process');
const path = require('path');

function activateTypst(context, binary, output, local) {
  const watches = new Map();
  const paused = new Set();
  const busy = new Set();
  const subscriptions = context.subscriptions;
  let disposed = false;
  const entry = doc => doc?.uri.scheme === 'file' && doc.fileName.endsWith('.typ');
  const trusted = () => vscode.workspace.isTrusted && !disposed;
  function launch(mode, file) {
    const args = ['typst', mode, ...(file ? [file] : [])];
    const watch = mode === 'watch';
    const child = spawn(binary, args, {
      stdio: [watch ? 'pipe' : 'ignore', 'pipe', 'pipe'], windowsHide: true,
      env: watch ? {...process.env, LAYMESH_WATCH_STDIN: '1'} : process.env
    });
    const task = {child, stopping: false};
    output.appendLine('laymesh ' + args.join(' '));
    for (const stream of [child.stdout, child.stderr]) {
      stream.setEncoding('utf8');
      stream.on('data', chunk => output.append(chunk));
    }
    let error;
    child.on('error', e => {error = e;});
    task.done = new Promise(resolve => child.once('close', code => {
      if (!task.stopping && !disposed && (error || code !== 0)) {
        output.show(true);
        vscode.window.showErrorMessage(error?.message || local('LayMesh Typst 操作失败，请查看输出。', 'LayMesh Typst failed. See Output for details.'));
      }
      resolve(!error && code === 0);
    }));
    return task;
  }
  async function stop(dir) {
    const task = watches.get(dir);
    if (!task) return;
    task.stopping = true;
    task.child.stdin?.end();
    const timeout = setTimeout(() => task.child.kill(), 2000);
    await task.done;
    clearTimeout(timeout);
  }
  function start(file) {
    const dir = path.dirname(file);
    if (!trusted() || watches.has(dir) || busy.has(dir)) return;
    const task = launch('watch', file);
    task.file = file;
    watches.set(dir, task);
    task.done.then(() => { if (watches.get(dir) === task) watches.delete(dir); });
  }
  function auto(doc) {
    if (!entry(doc) || !trusted() || doc.isDirty || !vscode.workspace.getWorkspaceFolder(doc.uri)) return;
    const enabled = vscode.workspace.getConfiguration('laymesh', doc.uri).get('typst.autoWatch', true);
    if (!enabled || paused.has(doc.fileName)) return;
    if (/^\s*#import\s+"@local\/laymesh:[^"]+"/m.test(doc.getText())) {
      start(doc.fileName);
    } else {
      const dir = path.dirname(doc.fileName);
      if (watches.get(dir)?.file === doc.fileName && !watches.get(dir).manual) void stop(dir);
    }
  }
  function register(name, handler) {
    subscriptions.push(vscode.commands.registerCommand('laymesh.typst' + name, async () => {
      if (!trusted()) return vscode.window.showWarningMessage(local('请先信任当前工作区。', 'A trusted workspace is required.'));
      return handler(vscode.window.activeTextEditor?.document);
    }));
  }
  register('Install', async () => {
    if (await launch('install').done) vscode.window.showInformationMessage(local('已安装 LayMesh 本地 Typst 包。', 'Installed the local LayMesh Typst package.'));
  });
  register('Init', async () => {
    const uri = await vscode.window.showSaveDialog({filters:{Typst:['typ']},saveLabel:local('新建 LayMesh 文档','Create LayMesh document')});
    if (uri?.scheme === 'file' && await launch('init', uri.fsPath).done) {
      return vscode.window.showTextDocument(await vscode.workspace.openTextDocument(uri));
    }
  });
  for (const mode of ['Watch', 'Stop', 'Sync', 'Build', 'Rebuild', 'Archive']) {
    register(mode, async doc => {
      if (!entry(doc)) return vscode.window.showWarningMessage(local('请先打开 .typ 入口文件。', 'Open a .typ entry file first.'));
      const file = doc.fileName, dir = path.dirname(file);
      if (busy.has(dir)) return;
      if (mode === 'Stop') {
        paused.add(watches.get(dir)?.file || file);
        return stop(dir);
      }
      const previous = watches.get(dir);
      busy.add(dir);
      try {
        if (doc.isDirty && !await doc.save()) return;
        await stop(dir);
        if (mode === 'Watch') {
          paused.delete(file);
        } else {
          const ok = await launch(mode.toLowerCase(),file).done;
          if (ok) output.show(true);
          return ok;
        }
      } finally {
        busy.delete(dir);
        if (mode !== 'Watch' && previous && !disposed) {
          start(previous.file);
          if (watches.has(dir)) watches.get(dir).manual = previous.manual;
        }
      }
      start(file);
      if (watches.has(dir)) watches.get(dir).manual = true;
    });
  }
  subscriptions.push(vscode.workspace.onDidOpenTextDocument(auto),
    vscode.workspace.onDidSaveTextDocument(auto),
    vscode.workspace.onDidCloseTextDocument(doc => {
      if (!entry(doc)) return;
      paused.delete(doc.fileName);
      const dir = path.dirname(doc.fileName);
      if (watches.get(dir)?.file === doc.fileName) void stop(dir);
    }),
    vscode.workspace.onDidChangeConfiguration(async event => {
      if (!event.affectsConfiguration('laymesh.typst.autoWatch')) return;
      await Promise.all([...watches].filter(([, t]) => !t.manual).map(([dir]) => stop(dir)));
      vscode.workspace.textDocuments.forEach(auto);
    }),
    {dispose() {disposed = true; for (const dir of watches.keys()) void stop(dir);}}
  );
  vscode.workspace.textDocuments.forEach(auto);
}
module.exports = {activateTypst};
