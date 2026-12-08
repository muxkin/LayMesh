#!/usr/bin/env python3
"""Run native contracts and require every legacy assertion's mapped check to pass."""
import argparse
import importlib.util
import json
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--offline', action='store_true')
    parser.add_argument('--log', type=Path, default=ROOT / 'release/verification/cargo-tests.log')
    parser.add_argument('--cli', type=Path, help='Use an existing laymesh CLI binary for Python contract tests')
    args = parser.parse_args()
    # Failed runs must not leave a previous success report looking current.
    args.log.with_name('assertion-coverage.json').unlink(missing_ok=True)
    subprocess.run([sys.executable, '-m', 'unittest', 'discover', '-s', 'migration/tests', '-v'], cwd=ROOT, check=True)
    args.log.parent.mkdir(parents=True, exist_ok=True)
    command = ['cargo', 'test', '--color', 'never', '--locked', '--workspace', '--message-format=json-render-diagnostics']
    if args.offline:
        command.append('--offline')
    spec = importlib.util.spec_from_file_location('assertion_gate', ROOT / 'migration/check-assertions.py')
    gate = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(gate)
    with args.log.open('w') as log:
        log.write('LAYMESH_CONTRACT_SOURCES ' + json.dumps(gate.source_manifest(ROOT), sort_keys=True) + '\n')
        log.flush()
        process = subprocess.Popen(command, cwd=ROOT, stdout=subprocess.PIPE,
                                   stderr=subprocess.STDOUT, text=True)
        for line in process.stdout:
            sys.stdout.write(line)
            log.write(line)
        status = process.wait()
    if status:
        raise SystemExit(status)
    # Large-cache capacity checks exercise the same real 16 MiB boundary in an
    # optimized build. Do not benchmark debug text shaping across thousands of
    # paragraphs in every ordinary workspace test run.
    capacity = ['cargo', 'test', '--color', 'never', '--locked', '--release',
                '-p', 'laymesh-core', '--test', 'cache_lifetime']
    if args.offline:
        capacity.append('--offline')
    with args.log.with_name('cache-capacity-tests.log').open('w') as log:
        subprocess.run(capacity, cwd=ROOT, stdout=log, stderr=subprocess.STDOUT, check=True)
    cli_path = args.cli
    if cli_path is not None:
        if os.name == 'nt' and not cli_path.suffix and not cli_path.is_file():
            cli_path = cli_path.with_suffix('.exe')
        cli_path = cli_path.resolve()
        if not cli_path.is_file():
            raise SystemExit(f'Missing LayMesh CLI binary: {cli_path}')
    else:
        subprocess.run(['cargo', 'build', '--locked', '-p', 'laymesh-cli'] + (['--offline'] if args.offline else []), cwd=ROOT, check=True)
        cli_path = ROOT / 'target/debug' / ('laymesh.exe' if os.name == 'nt' else 'laymesh')
    python_log = args.log.with_name('python-tests.log')
    env = os.environ.copy()
    env['LAYMESH_CLI'] = str(cli_path)
    env['PYTHONPATH'] = str(ROOT / 'python')
    with python_log.open('w') as log:
        log.write('LAYMESH_CONTRACT_SOURCES ' + json.dumps(gate.source_manifest(ROOT), sort_keys=True) + '\n')
        log.flush()
        process = subprocess.Popen([sys.executable, 'scripts/run-python-contracts.py'],
                                   cwd=ROOT, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        for line in process.stdout:
            sys.stdout.write(line)
            log.write(line)
        status = process.wait()
    if status:
        raise SystemExit(status)
    subprocess.run([sys.executable, 'migration/check-assertions.py', '--python-test-log', str(python_log), '--test-log', str(args.log),
                    '--output', str(args.log.with_name('assertion-coverage.json'))], cwd=ROOT, check=True)

if __name__ == '__main__':
    main()
