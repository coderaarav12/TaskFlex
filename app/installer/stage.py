"""Prepare a private installer payload from a fresh TaskFlex build."""
from pathlib import Path
import json
import os
import py_compile
import shutil
import subprocess
import sys
import zipfile

work = Path(sys.argv[1]).resolve()
source = work / 'input'
payload = work / 'payload'
widget_dir = payload / 'widgets'
widget_dir.mkdir(parents=True)
adapters = ('provider', 'tokens', 'profiles', 'feeds', 'hardware', 'google_login')


def copy_file(relative):
    file = source / relative
    if file.resolve() != file or not file.is_file():
        raise ValueError('Unexpected build input ' + str(relative))
    target = payload / relative
    target.parent.mkdir(exist_ok=True, parents=True)
    shutil.copyfile(file, target)


for name in ('TaskFlex.exe', 'TaskFlex.Settings.exe', 'LICENSE', 'NOTICE.txt', 'README.md',
             'widgets/catalog.txt', 'widgets/fields.json', 'widgets/LICENSE.txt',
             'widgets/THIRD-PARTY-NOTICES.txt'):
    copy_file(name)

exceptions = {
    'widgets/runtime/python.exe', 'widgets/runtime/pythonw.exe', 'widgets/runtime/python314.zip',
    'widgets/runtime/lib/pythonwin/Pythonwin.exe', 'widgets/runtime/lib/win32/pythonservice.exe',
    'widgets/runtime/lib/certifi/cacert.pem',
    'widgets/runtime/lib/cryptography-51.0.1.dist-info/sboms/cryptography-rust.cyclonedx.json',
    'widgets/runtime/lib/cryptography-51.0.1.dist-info/sboms/sbom.json',
}
# Keep source, headers and development samples out of the distributed installer.
source_types = {'.py', '.pyi', '.pyw', '.pys', '.h', '.c', '.cpp', '.asp', '.js', '.vbs', '.sh',
                '.sct', '.rc', '.idl', '.rs', '.cs', '.ps1', '.pdb', '.toml', '.lib', '.bat', '.cmd'}
for folder in ('licenses', 'widgets/packages', 'widgets/runtime'):
    for file in (source / folder).rglob('*'):
        if not file.is_file():
            continue
        relative = file.relative_to(source)
        if folder != 'licenses':
            if any(part.lower() in {'test', 'tests', 'demos', 'samples', 'examples', '__pycache__'}
                   for part in relative.parts[:-1]):
                continue
            if file.suffix.lower() == '.py':
                dest = (payload / relative).with_suffix('.pyc')
                dest.parent.mkdir(parents=True, exist_ok=True)
                py_compile.compile(str(file), str(dest), dfile=relative.as_posix(), doraise=True,
                                   invalidation_mode=py_compile.PycInvalidationMode.UNCHECKED_HASH)
                continue
            if file.suffix.lower() in source_types:
                continue
        if file.suffix.lower() in {'.log', '.env', '.key', '.pfx', '.pem', '.dpapi', '.exe', '.bin',
                                  '.lnk', '.xml', '.toml', '.ini', '.json', '.zip', '.db', '.sqlite',
                                  '.cs', '.rs', '.ps1', '.pdb', '.pyc'} and relative.as_posix() not in exceptions:
            raise ValueError('Review unexpected file ' + str(relative))
        if relative.as_posix() == 'widgets/runtime/python314.zip':
            # The embedded Python archive also contains a macOS development batch script.
            target = payload / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            with zipfile.ZipFile(file) as original, zipfile.ZipFile(target, 'x') as packaged:
                for entry in original.infolist():
                    if Path(entry.filename).suffix.lower() not in source_types:
                        packaged.writestr(entry, original.read(entry))
            continue
        copy_file(relative)

# Compile with the embedded interpreter so the bytecode version matches.
for name in adapters:
    py_compile.compile(str(source / 'widgets' / (name + '.py')), str(widget_dir / (name + '.pyc')),
                       dfile=name + '.py', doraise=True,
                       invalidation_mode=py_compile.PycInvalidationMode.UNCHECKED_HASH)

python = str(widget_dir / 'runtime' / 'python.exe')
env = dict(os.environ, TASKFLEX_TEST='1', TASKFLEX_HOME=str(work / 'mock-profile'))
for args in (['-c', 'import feeds, profiles, tokens, hardware, provider, google_login, win32crypt, requests, psutil, icalendar, recurring_ical_events, comtypes, pycaw.pycaw; import zoneinfo; zoneinfo.ZoneInfo("Europe/London")'],
             ['provider.pyc']):
    run = subprocess.run([python, '-B', *args], cwd=widget_dir, env=env,
                         capture_output=True, text=True, input='', check=True, timeout=20)
    if args[0] == 'provider.pyc' and json.loads(run.stdout.splitlines()[0])['connected'] != []:
        raise ValueError('Unexpected provider state')

notices = ['NOTICE.txt', 'licenses/RUST-LICENSES.txt', 'widgets/THIRD-PARTY-NOTICES.txt',
           'licenses/RUNTIME-LICENSES.txt']
for folder in ('winrust', 'compose', 'motion', 'shapes'):
    notices.extend(sorted((payload / 'licenses' / folder).glob('LICENSE-*')))
(work / 'notices.txt').write_text('\n\n'.join((payload / path).read_text(encoding='utf-8-sig')
                                              for path in notices), encoding='utf-8')
if any(p.suffix.lower() in source_types for p in payload.rglob('*') if p.is_file()):
    raise ValueError('Source file in installer payload')
print('Verified compiled adapters and bundled interpreter.')
