"""Build a local source archive from explicitly allowed project files."""
import sys
import zipfile
from pathlib import Path

root = Path(__file__).resolve().parents[1]
dest = Path(sys.argv[1]).resolve()
if dest.suffix != '.zip':
    raise ValueError('Specify a new .zip path')
patterns = [
    '.gitattributes', '.gitignore', 'Cargo.toml', 'Cargo.lock', 'LICENSE', 'NOTICE.txt', 'README.md', 'CHANGELOG.md',
    'CONTRIBUTING.md', 'docs/DESIGN.md', 'build.ps1', 'rustfmt.toml',
    'installer/screens/*.png', 'installer/Setup.cs', 'installer/TestClient.cs', 'installer/SetupWindow.xaml', 'installer/TaskFlex.iss',
    'installer/pack.ps1', 'installer/stage.py', 'installer/verify-upgrade.ps1', 'installer/update-public.xml',
    'installer/verify-updater.ps1', 'installer/TestUpdater.cs', 'verify-interactions.ps1',
    'verify-live.ps1', 'verify-live-wallpaper.ps1', 'verify-settings.py', 'settings/*.cs', 'settings/build.ps1',
    'crates/*/Cargo.toml', 'crates/*/LICENSE-*', 'crates/**/*.rs',
    'crates/core/src/lang/*.txt', 'crates/shell/res/TaskFlex.*',
    'licenses/**/*.txt', 'licenses/winrust/LICENSE-*', 'runtime/*.py',
    'runtime/requirements-win.txt', 'widgets/*.py', 'widgets/LICENSE.txt',
    'widgets/THIRD-PARTY-NOTICES.txt', 'widgets/fields.json',
    'widgets/catalog.txt', 'widgets/packages/**/*',
]
allowed = set()
for pattern in patterns:
    files = [p for p in root.glob(pattern) if p.is_file()]
    if not files:
        raise ValueError('Missing files for '+pattern)
    for file in files:
        relative = file.relative_to(root)
        if any(part in relative.parts for part in ('bin','__pycache__')) or file.suffix == '.pyc':
            continue
        if (file.resolve() != file or file.suffix.lower() in {'.exe','.lnk','.dpapi','.bin','.pem','.key','.log','.env'}
                or (file.suffix == '.json' and file.name != 'fields.json')):
            raise ValueError('Unexpected input '+str(relative))
        allowed.add(relative)
for path in ('Cargo.lock','Cargo.toml','crates/shell/res/TaskFlex.ico','crates/shell/res/TaskFlex.manifest'):
    if Path(path) not in allowed:
        raise ValueError('Missing '+path)
dest.parent.mkdir(exist_ok=True,parents=True)
with zipfile.ZipFile(dest,'x',compression=zipfile.ZIP_DEFLATED) as archive:
    for path in sorted(allowed):
        archive.write(root/path,path.as_posix())
with zipfile.ZipFile(dest) as archive:
    if archive.testzip() is not None:
        raise RuntimeError('Archive check failed')
print('Source files:',len(allowed))
