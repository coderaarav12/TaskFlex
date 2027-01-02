"""Extract third-party copyright and license texts from the locked Rust dependencies."""
import json
from pathlib import Path
import subprocess
import sys

root = Path(__file__).resolve().parents[1]
target = sys.argv[1] if len(sys.argv)>1 else 'x86_64-pc-windows-gnu'
metadata = json.loads(subprocess.check_output([
    'cargo', 'metadata', '--locked', '--offline', '--filter-platform', target, '--format-version', '1'
], cwd=root))
texts = {}
lines = ['TaskFlex 1.1.0 — Rust dependency notices', '']
for package in sorted(metadata['packages'],key=lambda p: (p['name'],p['version'])):
    if not package['source']:
        continue
    name = package['name']+' '+package['version']
    directory = Path(package['manifest_path']).parent
    files = sorted(f for f in directory.iterdir() if f.is_file() and
                   f.name.upper().startswith(('LICENSE','COPYING','UNLICENSE','NOTICE')))
    if not files:
        raise ValueError('Missing license for '+name)
    refs = []
    for f in files:
        text = f.read_text(encoding='utf-8-sig').strip()
        index = texts.setdefault(text,len(texts)+1)
        refs.append(str(index))
    lines.append(name+'  |  '+str(package['license'])+'  |  '+', '.join(refs))
for text,index in texts.items():
    lines.extend(['', '=== '+str(index)+' ===', '', text])
(root/'licenses/RUST-LICENSES.txt').write_text('\n'.join(lines)+'\n',encoding='utf-8', newline='\n')
print('Collected',len(texts),'distinct license and notice texts')
