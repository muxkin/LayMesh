"""Stage hashed, precompressed Rust WASM assets."""
import gzip
import hashlib
import json
from pathlib import Path


def compressed_file(path, data):
    path.write_bytes(data)
    compressed = gzip.compress(data, compresslevel=9, mtime=0)
    path.with_name(path.name + '.gz').write_bytes(compressed)
    sizes = {'raw': len(data), 'gzip': len(compressed)}
    try:
        import brotli
        compressed = brotli.compress(data, quality=11)
        path.with_name(path.name + '.br').write_bytes(compressed)
        sizes['brotli'] = len(compressed)
    except ImportError:
        pass
    return sizes


def stage_rust(output):
    output = Path(output)
    original = output / 'laymesh_wasm_bg.wasm'
    if original.exists():
        data = original.read_bytes()
    else:
        data = (output / json.loads((output / 'manifest.json').read_text())['wasm']).read_bytes()
    digest = hashlib.sha256(data).hexdigest()
    name = f'laymesh_wasm_bg-{digest[:20]}.wasm'
    sizes = compressed_file(output / name, data)
    bindings = output / 'laymesh_wasm.js'
    import re
    text = re.sub(r'laymesh_wasm_bg(?:-[a-f0-9]+)?\.wasm', name, bindings.read_text())
    bindings.write_text(text)
    (output / 'manifest.json').write_text(json.dumps({'wasm': name, 'sha256': digest, 'sizes': sizes}, indent=2) + '\n')
    for file in output.glob('laymesh_wasm_bg*.wasm*'):
        if not file.name.startswith(name):
            file.unlink()
    return name
