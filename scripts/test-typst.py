"""End-to-end local package, cache and watch tests in a fresh Typst data directory."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess as sp
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--binary', type=Path, default=ROOT / 'target/release/laymesh')
parser.add_argument('--tinymist', type=Path)
parser.add_argument('--code', type=Path, help='VS Code executable for the staged extension host smoke test')
opts = parser.parse_args()
engine = opts.binary.resolve()
if opts.tinymist:
    opts.tinymist = opts.tinymist.resolve()


def run(*args, ok=True):
    result = sp.run(args, text=True, capture_output=True, timeout=60)
    assert (result.returncode == 0) == ok, (args, result.stdout, result.stderr)
    return result.stdout if ok else result.stderr


def build(ok=True):
    return run(engine, 'typst', 'build', 'main.typ', ok=ok)


def wait_for(check):
    for _ in range(120):
        if check():
            return
        time.sleep(.1)
    raise AssertionError('Expected watch update did not arrive')


def test():
    files = [Path('lay_cache_inline.pdf'), Path('figs/lay_cache_curve.pdf'), Path('figs/lay_cache_bars.pdf')]
    before = set(Path('.').rglob('*'))
    assert '3 rendered' in build()
    assert set(Path('.').rglob('*')) - before == {*files, Path('main.pdf')}
    for pdf in files:
        raw = pdf.read_bytes()
        assert b'<lm:Build>' in raw and b'canvas(' not in raw and str(Path.cwd()).encode() not in raw
    stamps = [f.stat().st_mtime_ns for f in files]
    assert '0 rendered, 3 cached' in build()
    assert stamps == [f.stat().st_mtime_ns for f in files]
    if opts.tinymist:
        run(opts.tinymist, 'compile', 'main.typ', 'tinymist.pdf')
    print('PASS single-PDF layout, fresh process cache hits and local package', flush=True)
    csv = Path('figs/assets/counts.csv')
    raw = csv.read_bytes()
    csv.write_bytes(raw.replace(b',20,', b',19,'))
    assert 'dependency changed' in run('typst', 'compile', 'main.typ', ok=False)
    assert '1 rendered, 2 cached' in build()
    assert [s != f.stat().st_mtime_ns for s, f in zip(stamps, files)] == [False, False, True]
    assert '19.0' in run('pdftotext', 'main.pdf', '-')
    previous = Path('main.pdf').read_bytes()
    csv.unlink()
    build(False)
    assert Path('main.pdf').read_bytes() == previous
    csv.write_bytes(raw)
    assert '1 rendered' in build()
    damaged = bytearray(files[0].read_bytes())
    damaged[-20] ^= 1
    files[0].write_bytes(damaged)
    assert 'damaged' in run('typst', 'compile', 'main.typ', ok=False)
    assert '1 rendered' in build()
    config = Path('figs/.laymesh.json')
    config.write_text('{"export":{"dpi":300}}')
    assert '2 rendered, 1 cached' in build()
    config.unlink()
    assert '2 rendered, 1 cached' in build()
    files[0].write_bytes(b'unrelated user file')
    assert 'Unrecognized file' in build(False)
    assert files[0].read_bytes() == b'unrelated user file'
    files[0].unlink()
    assert '1 rendered' in build()
    files[0].write_bytes(files[1].read_bytes())
    assert 'mismatched PDF' in run('typst', 'compile', 'main.typ', ok=False)
    assert '1 rendered' in build()
    print('PASS stale CSV and damaged cache, missing dependency and file ownership', flush=True)
    source = Path('main.typ')
    base = source.read_text()
    source.write_text(base+'\n#lay("inline", body: "different")')
    assert 'Conflicting figure ID' in build(False)
    source.write_text(base+'\n#lay("inline.lay")')
    assert 'Conflicting figure ID' in build(False)
    source.write_text(base.replace('lay("curve")','lay("../curve.lay")'))
    assert 'project-relative' in build(False)
    source.write_text(base.replace('lay("curve")','lay("figs/curve.lay")'))
    curve = Path('figs/curve.lay')
    curve.write_bytes(curve.read_bytes().replace(b'\r\n', b'\n').replace(b'\n', b'\r\n'))
    build()
    run(engine, 'typst', 'init', 'new.typ')
    run(engine, 'typst', 'init', 'new.typ', ok=False)
    print('PASS duplicate IDs, directory boundary, explicit path, CRLF and init', flush=True)
    proc = sp.Popen([engine, 'typst', 'watch', 'main.typ'], stdout=sp.PIPE, stderr=sp.STDOUT, text=True)
    try:
        assert 'cached' in proc.stdout.readline()
        assert 'writer already running' in build(False)
        for n in range(10, 18):
            csv.write_bytes(raw.replace(b',20,', f',{n},'.encode()))
            time.sleep(.025)
        wait_for(lambda: '17.0' in run('pdftotext',files[2],'-'))
        source.write_text(base.replace('Signal', 'Intensity'))
        wait_for(lambda: 'Intensity' in run('pdftotext',files[0],'-'))
        run('typst', 'compile', 'main.typ')
    finally:
        proc.terminate()
        proc.wait(timeout=10)
    assert '0 rendered' in build()
    assert '3 rendered, 0 cached' in run(engine, 'typst', 'rebuild', 'main.typ')
    with sp.Popen([engine, 'typst', 'watch', 'main.typ'], stdin=sp.PIPE, stdout=sp.PIPE,
                  env=dict(os.environ, LAYMESH_WATCH_STDIN='1'), text=True) as child:
        try:
            assert 'cached' in child.stdout.readline()
            child.stdin.close()
            assert child.wait(timeout=10) == 0
        finally:
            if child.poll() is None:
                child.kill()
    if shutil.which('pdftocairo'):
        run(engine, 'typst', 'archive', 'main.typ')
        assert Path('main-a2b.pdf').read_bytes().startswith(b'%PDF')
    print('PASS concurrent writers, rapid edits, recovery, archive')


def test_same_name():
    # Identical figure source, different chapter-local CSVs, then repeat the first.
    a, b = Path('chapter A/plot'), Path('第二章/plot')
    for folder in (a, b):
        shutil.copytree(ROOT / 'examples/typst/figs', folder, ignore=shutil.ignore_patterns('*.pdf'))
        (folder / 'bars.lay').rename(folder / 'figure.lay')
    source = Path('main.typ')
    header = source.read_text().splitlines()[:2]
    pages = [f'#lay("{folder.as_posix()}/figure.lay")' for folder in (a, b, a)]
    source.write_text('\n'.join(header) + '\n#set page(width: 100mm, height: 76mm, margin: 5mm)\n'
                      + '\n#pagebreak()\n'.join(pages))
    assert '2 rendered, 0 cached' in build()
    assert '0 rendered, 2 cached' in build()
    first = a / 'lay_cache_figure.pdf'
    stamp = first.stat().st_mtime_ns
    csv = b / 'assets/counts.csv'
    csv.write_bytes(csv.read_bytes().replace(b',20,', b',13,'))
    assert '1 rendered, 1 cached' in build()
    assert first.stat().st_mtime_ns == stamp
    assert '20.0' in run('pdftotext', first, '-')
    assert '13.0' in run('pdftotext', b / 'lay_cache_figure.pdf', '-')
    with sp.Popen([engine, 'typst', 'watch', 'main.typ'], stdout=sp.PIPE, text=True) as watcher:
        try:
            assert '0 rendered, 2 cached' in watcher.stdout.readline()
            csv.write_bytes(csv.read_bytes().replace(b',13,', b',14,'))
            wait_for(lambda: '14.0' in run('pdftotext', b / 'lay_cache_figure.pdf', '-'))
            assert first.stat().st_mtime_ns == stamp
        finally:
            watcher.terminate()
            watcher.wait(timeout=10)
    run('typst', 'compile', 'main.typ')
    if shutil.which('pdftocairo'):
        run(engine, 'typst', 'archive', 'main.typ')
        assert not list(Path('.').glob('.laymesh-svg-*'))
        # Compare page pixels because PDF/A may convert labels to outlines.
        images = [sp.check_output(['pdftocairo', '-png', '-singlefile', '-f', str(page),
                                   '-r', '72', 'main-a2b.pdf', '-'], timeout=30)
                  for page in (1, 2, 3)]
        assert images[0] == images[2] and images[0] != images[1]
    print('PASS chapter-local duplicate filenames, repeated reference and isolated data changes')


with tempfile.TemporaryDirectory() as tmp:
    project = Path(tmp)/'图表 project'
    shutil.copytree(ROOT/'examples/typst',project,ignore=shutil.ignore_patterns('*.pdf'))
    os.environ['TYPST_PACKAGE_PATH'] = str(Path(tmp)/'packages')
    os.chdir(project)
    try:
        test()
        test_same_name()
    finally:
        os.chdir(ROOT)

    if opts.code:
        host = Path(tmp) / 'host'
        shutil.copytree(ROOT / 'examples/typst', host, ignore=shutil.ignore_patterns('*.pdf'))
        (host / '.test-workspace').touch()
        env = {**os.environ, 'TYPST_PACKAGE_PATH': str(Path(tmp) / 'host-packages')}
        env.pop('ELECTRON_RUN_AS_NODE', None)
        sp.run([
            opts.code, '--no-sandbox', '--disable-gpu', '--disable-updates',
            '--disable-workspace-trust', '--skip-welcome', '--skip-release-notes', '--new-window',
            '--user-data-dir=' + str(Path(tmp) / 'profile'),
            '--extensions-dir=' + str(Path(tmp) / 'extensions'),
            '--extensionDevelopmentPath=' + str(ROOT / 'extensions/vscode'),
            '--extensionTestsPath=' + str(ROOT / 'scripts/vscode-typst.cjs'), host,
        ], env=env, check=True, timeout=90)
