"""TaskFlex's read-only Codex limits adapter. Login/logout are explicit user actions."""
import datetime as dt
import json
import os
from pathlib import Path
import re
import shutil
import subprocess as sp
import sys
import threading
from concurrent.futures import ThreadPoolExecutor

LOCAL = Path(os.environ.get('LOCALAPPDATA', Path.home()))
BINARY = LOCAL / 'Programs/OpenAI/Codex/bin/codex.exe'
CLI = str(BINARY) if BINARY.exists() else shutil.which('codex.exe')
ROOT = Path(os.environ.get("TASKFLEX_HOME") or LOCAL / "TaskFlex Next") / "profiles"

def context(key, create=False):
    env = os.environ.copy()
    for var in ('OPENAI_API_KEY', 'CODEX_API_KEY', 'CODEX_ACCESS_TOKEN', 'CODEX_THREAD_ID'):
        env.pop(var, None)
    if key:
        if not re.fullmatch('[0-9a-f]{32}', key):
            raise ValueError()
        home = ROOT / key
        if create:
            home.mkdir(parents=True, exist_ok=False)
            (home / 'config.toml').write_text('cli_auth_credentials_store = "file"\n')
        if not (home / 'config.toml').is_file():
            raise FileNotFoundError()
        env['CODEX_HOME'] = str(home)
    else:
        home = Path(env.get('CODEX_HOME') or Path.home()/'.codex')
    return dict(env=env, cwd=home, creationflags=getattr(sp,'CREATE_NO_WINDOW',0),
                stderr=sp.DEVNULL)

def snapshot(key):
    with sp.Popen([CLI,'app-server','--listen','stdio://'], stdin=sp.PIPE, stdout=sp.PIPE,
                  **context(key)) as p:
        timeout = threading.Timer(14, p.kill)
        timeout.start()
        def request(method, params, seq=None):
            msg = dict(method=method,params=params)
            if seq is not None:
                msg['id'] = seq
            p.stdin.write(json.dumps(msg).encode()+b'\n')
            p.stdin.flush()
            if seq is None:
                return
            for line in p.stdout:
                reply=json.loads(line)
                if reply.get('id') == seq:
                    return reply['result']
            raise TimeoutError()
        try:
            request('initialize',{'clientInfo':dict(name='taskflex',title='TaskFlex',version='1.0')},1)
            request('initialized',{})
            # Keep the identity and the limits on the same isolated app-server connection.
            account = {}
            try:
                account = request('account/read', {'refreshToken':False}, 2).get('account') or {}
            except KeyError:
                pass
            email = account.get('email') if account.get('type') == 'chatgpt' else ''
            try:
                limits=request('account/rateLimits/read',{},3)
                window=(limits.get('rateLimitsByLimitId') or {}).get('codex') or limits.get('rateLimits') or {}
            except (KeyError, TimeoutError, BrokenPipeError):
                window={}
            return dict(window, email=email or '')
        finally:
            timeout.cancel()
            if p.poll() is None:
                p.terminate()

def format_limits(limits):
    values, rows, windows = [], [], []
    for slot in ('primary','secondary'):
        w=limits.get(slot)
        if not w:
            continue
        left = 100 - float(w['usedPercent'])
        if not 0 <= left <= 100:
            raise ValueError()
        minutes=w.get('windowDurationMins')
        title = ('Weekly' if minutes==10080 else '%gh'%(minutes/60) if minutes and minutes%60==0
                 else '%dm'%minutes if minutes else slot.title())
        reset=w.get('resetsAt')
        rows.append(title + ('   ·   Resets '+dt.datetime.fromtimestamp(reset).strftime('%d %b, %H:%M') if reset else ''))
        values.append(left)
        windows.append(title)
    if not values:
        raise ValueError()
    return dict(value='%g%% left'%values[0],detail='Codex',points=values,rows=rows,windows=windows)

def read(key):
    try:
        data=snapshot(key)
        try:
            usage=format_limits(data)
        except (KeyError, ValueError, TypeError):
            usage={'error':'Limits unavailable'}
        return dict(profile=key,email=data.get('email',''),**usage)
    except Exception:
        return dict(profile=key,error='Limits unavailable' if CLI else 'Install Codex CLI')

def accounts(ids):
    with ThreadPoolExecutor(max_workers=6) as pool:
        main,*others=pool.map(read,['',*ids])
    return dict(main,accounts=others)

if __name__=='__main__':
    op,key=sys.argv[1:]
    if op not in ('login','logout') or not key or not CLI:
        sys.exit(1)
    sys.exit(sp.run([CLI,op],stdin=sp.DEVNULL,stdout=sp.DEVNULL,timeout=155,
                    **context(key,op=='login')).returncode)
