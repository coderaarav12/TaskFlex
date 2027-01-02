"""Drive the isolated TaskFlex Settings build with the shell's synthetic state."""
import os, json, subprocess, shutil, threading
from pathlib import Path
root=Path(__file__).resolve().parent
lab=root/'target/settings-test'
os.chdir(lab)
os.environ.update(TASKFLEX_TEST='1',TASKFLEX_HOME=str(lab/'sample'))
subprocess.run([str(lab/'TaskFlex.exe'),'--render','preferences-fixture','demo.json'],check=True,timeout=15)
fixture=json.loads(Path('demo.json').read_text(encoding='utf-8'))
dest=root/'evidence'
dest.mkdir(exist_ok=True)
with subprocess.Popen([str(lab/'TaskFlex.Settings.exe'),'--preferences'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,
                      text=True,encoding='utf-8',creationflags=subprocess.CREATE_NO_WINDOW) as p:
    timeout=threading.Timer(45,p.kill)
    timeout.daemon=True
    timeout.start()
    commands=Path('wallpaper-command.txt')
    commands.unlink(missing_ok=True)
    for page in ['Taskbar','Appearance','Layout','Widget library','Start menu','Home panel','Accounts','ChatGPT Usage',
                 'Pinned apps','Shortcuts','Privacy','Weather and feeds','General','Startup and alerts','About TaskFlex','hardware','Live wallpapers','lively-ready','lively-light','light','lively-small','narrow']:
        data=fixture.copy()
        data['page']='Live wallpapers' if page.startswith('lively-') else 'Widget library' if page in ('narrow','hardware') else 'Appearance' if page=='light' else 'Accounts' if page=='ChatGPT Usage' else page
        data['target']=page if page=='ChatGPT Usage' else ''
        if page in ['light','narrow','lively-light']:data['dark']=False
        data['capture']=page.lower().replace(' ','-')
        print(json.dumps(data),file=p.stdin,flush=True)
        for line in p.stdout:
            reply=json.loads(line)
            if reply.get('op')=='captured':
                assert reply['key']==data['capture']
                path=Path('settings-'+data['capture']+'.png')
                shutil.copy2(path,dest/path.name)
                if page=='Live wallpapers':assert not commands.exists()
                if page in ('lively-ready','lively-light'):
                    assert commands.read_text() == r'setwp --file "C:\Sample\Aurora over water.mp4" --monitor 1'
                    commands.unlink()
                print('Captured',page,flush=True)
                break
        else:raise RuntimeError('No screenshot for '+page)
    timeout.cancel()
