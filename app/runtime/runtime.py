"""Build the hash-pinned x64 runtime used by the widget adapters."""
from pathlib import Path
import hashlib
import shutil
import subprocess
import sys
import urllib.request
import zipfile

project = Path(__file__).resolve().parents[1]
lock = project / 'runtime/requirements-win.txt'
version = '3.14.11'
digest = '52b9775fe08eb7344068fb2ea161482cd78fdccbbe921603271cd60aaaec5964'
archive = project / 'output/compiler' / f'python-{version}-embed-amd64.zip'
archive.parent.mkdir(parents=True, exist_ok=True)
if not archive.exists():
    urllib.request.urlretrieve(f'https://www.python.org/ftp/python/{version}/{archive.name}', archive)
if hashlib.sha256(archive.read_bytes()).hexdigest() != digest:
    raise SystemExit('The Python runtime does not match the published SHA-256.')
directory = Path(sys.argv[1]).resolve()
directory.mkdir(parents=True, exist_ok=False)
with zipfile.ZipFile(archive) as bundle:
    bundle.extractall(directory)
subprocess.run([sys.executable, '-m', 'pip', '--disable-pip-version-check', 'install',
                '--no-compile', '--only-binary=:all:', '--platform', 'win_amd64', '--no-deps',
                '--python-version', '3.14', '--abi', 'cp314', '--target', str(directory / 'lib'),
                '--require-hashes', '-r', str(lock), '--quiet'], check=True)
(directory / 'python314._pth').write_text(
    'python314.zip\n.\n..\n../packages\nlib\nlib/win32\nlib/win32/lib\nlib/pywin32_system32\n', 'ascii')
for dll in (directory / 'lib/pywin32_system32').glob('*.dll'):
    shutil.copyfile(dll, directory / dll.name)
subprocess.run([str(directory / 'python.exe'), '-B', '-c',
                'import requests,sqlite3,win32crypt,google_auth_oauthlib,cryptography,ssl'], check=True)
