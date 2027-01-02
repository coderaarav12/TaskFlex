"""TaskFlex widget adapters. Only JSON over stdio."""
import concurrent.futures
import datetime
import json
import os
from pathlib import Path
import queue
import re
import shutil
import tempfile
import subprocess
import sys
import threading
import time
import uuid

import tokens
import hardware
sys.path.insert(0,str(Path(__file__).resolve().parent/"packages"))

ROOT = Path(__file__).resolve().parent
FIELDS = json.loads((ROOT / "fields.json").read_text(encoding="utf-8-sig"))
HOME = Path(os.getenv("TASKFLEX_HOME") or Path(os.getenv("LOCALAPPDATA", Path.home())) / "TaskFlex Next")
TESTING = "TASKFLEX_TEST" in os.environ
DEFAULTS = {"Currency":["USD/INR","1"], "Stock Chart":["MSFT"],
            "Stock Watchlist":["MSFT,AAPL,NVDA"], "Crypto":["BTCUSDT"]}
LOCAL = {"ChatGPT Usage","Pi Usage","Claude Usage","Claude Plan Usage","Gemini Usage",
         "OpenCode Plan Usage","OpenCode Usage","Microphone","Temperature","Language","World Time","World Clocks"}
GROUPS = [row.split("|") for row in (ROOT/"catalog.txt").read_text(encoding="utf-8-sig").splitlines()]
AI = next(row[2:] for row in GROUPS if row[0]=="AI")
FINANCE = [s for s in next(row[2:] for row in GROUPS if row[0]=="Finance") if s in FIELDS]
vault = HOME / "widget-connections.bin"


def unlock():
    if TESTING or not vault.exists():
        return {}
    import win32crypt
    return json.loads(win32crypt.CryptUnprotectData(vault.read_bytes(), None, None, None, 0)[1])


def store(data):
    if TESTING:
        raise ValueError()
    import win32crypt
    HOME.mkdir(parents=True, exist_ok=True)
    raw = json.dumps(data).encode()
    temp = vault.with_suffix(".tmp")
    temp.write_bytes(win32crypt.CryptProtectData(raw, "TaskFlex", None, None, None, 0))
    temp.replace(vault)


def legacy_vault():
    if TESTING or os.getenv("TASKFLEX_TRIAL") == "1" or "TASKFLEX_HOME" in os.environ:
        return None
    local = Path(os.environ["LOCALAPPDATA"])
    return next((p / "connections.bin" for p in (ROOT.parent, local / "Programs/TaskFlex")
                 if (p / "connections.bin").is_file()), None)


def protected_json(path):
    import win32crypt
    if path.stat().st_size > 4 * 1024 * 1024:
        raise ValueError()
    blob = path.read_bytes()
    value = json.loads(win32crypt.CryptUnprotectData(blob, None, None, None, 0)[1])
    if not isinstance(value, dict):
        raise ValueError()
    return value, blob


def restore_profile(ident, local):
    # Keep profile isolation. Never import old commands, plug-ins or configuration.
    root = HOME / "profiles"
    dest = root / ident
    if dest.exists():
        return (dest / "config.toml").is_file() and (dest / "auth.json").is_file()
    for app in ("TaskFlex", "Orbit"):
        auth = local / app / "profiles" / ident / "auth.json"
        if not auth.is_file() or auth.is_symlink() or auth.stat().st_size > 1024 * 1024:
            continue
        raw = auth.read_bytes()
        if not isinstance(json.loads(raw), dict):
            continue
        root.mkdir(parents=True, exist_ok=True)
        tmp = Path(tempfile.mkdtemp(dir=root))
        try:
            (tmp / "config.toml").write_text('cli_auth_credentials_store = "file"\n')
            (tmp / "auth.json").write_bytes(raw)
            tmp.rename(dest)
        finally:
            if tmp.exists():
                shutil.rmtree(tmp)
        return True
    return False


def restore_google(key, directory):
    from google_login import scopes
    scope = scopes.get(key)
    if not scope:
        return False
    target = HOME / ("taskflex-" + scope + ".bin")
    for path in (target, directory / target.name, directory / ("orbit-" + scope + ".bin")):
        if not path.is_file():
            continue
        data, blob = protected_json(path)
        if not data.get("refresh_token"):
            return False
        if path != target:
            HOME.mkdir(parents=True, exist_ok=True)
            with target.open("xb") as stream:
                stream.write(blob)
        return True
    return False


def import_accounts(current, previous):
    if not previous:
        return current, "Previous accounts could not be found."
    try:
        old, _ = protected_json(previous)
    except Exception:
        return current, "Could not unlock previous connections under this Windows account."
    data = current.copy()
    ids = list(data.get("profiles", []))
    aliases = dict(data.get("aliases", {}))
    skipped = False
    for key in FIELDS:
        if key not in old or key in data:
            continue
        values = old[key]
        try:
            if values == ["@google"]:
                ok = restore_google(key, previous.parent)
            else:
                ok = (isinstance(values, list) and len(values) == len(FIELDS[key]) and values
                      and all(isinstance(v, str) for v in values) and values[0].strip())
            if ok:
                data[key] = values
            else:
                skipped = True
        except Exception:
            skipped = True
    profiles = old.get("Orbit profiles", [])
    if not isinstance(profiles, list):
        skipped, profiles = True, []
    for ident in profiles:
        if not isinstance(ident, str) or not re.fullmatch("[a-f0-9]{32}", ident):
            skipped = True
            continue
        if ident in ids:
            continue
        try:
            if restore_profile(ident, Path(os.environ["LOCALAPPDATA"])):
                ids.append(ident)
            else:
                skipped = True
        except Exception:
            skipped = True
    for ident in ["", *ids]:
        alias = old.get("alias." + ident)
        if isinstance(alias, list) and alias and isinstance(alias[0], str) and alias[0].strip():
            aliases.setdefault(ident, alias[0].strip()[:100])
    if ids:
        data["profiles"] = ids
    if aliases:
        data["aliases"] = aliases
    if data != current:
        try:
            store(data)
        except Exception:
            return current, "Could not save imported accounts. Current connections are unchanged."
    if skipped:
        return data, "Some connections could not be restored. Sign in again for missing accounts."
    return data, "Previous accounts imported." if data != current else "No missing accounts to import."


def read(key, fields, ids, action):
    if TESTING:
        return dict(sources={}) if key=="tokens" else dict(error="No sample data")
    if key=="tokens":
        return tokens.collect(Path.home())
    if key in ("World Time","World Clocks"):
        import zoneinfo
        clocks = ["London","New York","Tokyo"]
        zones = ["Europe/London","America/New_York","Asia/Tokyo"]
        times = [datetime.datetime.now(zoneinfo.ZoneInfo(z)).strftime("%H:%M") for z in zones]
        return dict(value=times[0]+" LON",detail="World clocks",rows=[n+"   "+t for n,t in zip(clocks,times)])
    if key=="Language":
        import ctypes,locale
        user=ctypes.windll.user32
        thread=user.GetWindowThreadProcessId(user.GetForegroundWindow(),None)
        return dict(value=locale.windows_locale.get(user.GetKeyboardLayout(thread)&65535,"--").split("_")[0].upper())
    if key in hardware.KEYS:
        return hardware.read(key)
    import feeds
    feeds.today = datetime.date.today()
    if key=="Microphone":
        # COM calls run on their own thread.
        import comtypes
        comtypes.CoInitialize()
        try:
            return feeds.run(dict(name=key, fields=fields, action=action))
        finally:
            comtypes.CoUninitialize()
    return feeds.run(dict(name=key, fields=fields, profiles=ids, action=action))


def sign_in(key, ident):
    if TESTING:
        raise ValueError()
    if key=="ChatGPT Usage":
        ident=ident or uuid.uuid4().hex
        cmd=["profiles.py","logout" if ident in config.get("profiles",[]) else "login",ident]
    else:
        cmd=["google_login.py",key]
    if Path(__file__).suffix == ".pyc":
        cmd[0] = str(ROOT / (cmd[0] + "c"))
    subprocess.run([sys.executable,"-B",*cmd],check=True,stdin=subprocess.DEVNULL,
                   stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,timeout=180,
                   creationflags=subprocess.CREATE_NO_WINDOW)
    return ident


def emit(**kw):
    print(json.dumps(kw,allow_nan=False),flush=True)


def receive(q):
    try:
        for line in sys.stdin.buffer:
            q.put(json.loads(line))
    finally:
        q.put(None)


def main():
    global config
    try:
        config=unlock()
    except Exception:
        config={}
        emit(error="Could not unlock saved connections")
        return
    previous = legacy_vault()
    message = ""
    if previous and not vault.exists():
        config, message = import_accounts(config, previous)

    def status(text=""):
        emit(connected=[k for k in config if k in FIELDS],profiles=config.get("profiles",[]),
             aliases=config.get("aliases", {}), legacy=bool(previous), status=text,
             google=(ROOT/"google-desktop.json").is_file())
    status(message)
    q=queue.Queue()
    threading.Thread(target=receive,args=(q,),daemon=True).start()
    pool=concurrent.futures.ThreadPoolExecutor(6)
    due, jobs, cache, actions, wanted = {}, {}, {}, {}, set()
    login=None
    while True:
        try:
            req=q.get(timeout=.25)
            if req is None:
                break
            key=req.get("key","")
            op=req.get("cmd")
            if op=="importAccounts":
                if login is not None:
                    emit(error="Finish signing in before importing accounts.")
                    continue
                config, message = import_accounts(config, previous)
                jobs.clear()
                cache.clear()
                due.clear()
                status(message)
            if op=="sync":
                wanted=set(req["keys"])
                if "AI Limits" in wanted:
                    wanted.update(AI)
                if "Total Revenue" in wanted:
                    wanted.update(k for k in FINANCE if k in config)
            if op=="refresh":
                due.clear()
            if op=="toggle" and key=="Microphone":
                actions[key]="toggle"
                due.pop(key,None)
            if op in ("save","clear") and key in FIELDS:
                data=config.copy()
                if op=="save":
                    values=req["values"]
                    if len(values)!=len(FIELDS[key]) or not values[0].strip():
                        emit(error="Fill in the first field before saving")
                        continue
                    data[key]=values
                else:
                    data.pop(key,None)
                store(data)
                previous=config.get(key)
                config=data
                if previous==["@google"] and key in ("YouTube", "Gmail", "Search Console"):
                    from google_login import location
                    location(key).unlink(missing_ok=True)
                cache.pop(key,None)
                jobs.pop(key,None)
                due.pop(key,None)
                status()
                emit(saved=key, value={})
            if op in ("login","logout") and login is None:
                ident=req.get("profile","")
                if key in ("Gmail","Search Console","YouTube","ChatGPT Usage") and (
                        (op=="login" and not ident) or (op=="logout" and ident in config.get("profiles",[]))):
                    login=(key,op,pool.submit(sign_in,key,ident))
            if op=="note":
                HOME.mkdir(parents=True,exist_ok=True)
                (HOME/"notes.txt").write_text(req["text"],encoding="utf-8")
        except queue.Empty:
            pass
        except Exception:
            emit(error="Could not save local settings")
        if login and login[2].done():
            k,op,job=login
            login=None
            try:
                ident=job.result()
                data=config.copy()
                if k=="ChatGPT Usage":
                    ids=list(data.get("profiles",[]))
                    if op=="login": ids.append(ident)
                    else:
                        ids.remove(ident)
                        data["aliases"] = {k:v for k,v in data.get("aliases", {}).items() if k != ident}
                    data["profiles"]=ids
                else:
                    data[k]=["@google"]
                store(data)
                config=data
                status()
                due.pop(k,None)
            except Exception:
                emit(error="Sign-in or sign-out did not finish")
        for k,job in list(jobs.items()):
            if not job.done():
                continue
            del jobs[k]
            try:
                result=job.result()
                json.dumps(result,allow_nan=False)
            except Exception:
                result={"error":"Unavailable"}
            cache[k]=result
            if k=="tokens":
                emit(tokens=result if "sources" in result else {"error":True})
            elif k in wanted:
                emit(key=k,value=result)
            due[k]=time.monotonic()+(5 if k in hardware.KEYS or k in ("Language","Microphone") else 30 if k.startswith("World") else 120 if k=="tokens" or k in LOCAL else 600)
        for k in wanted:
            if k in jobs or time.monotonic()<due.get(k,0):
                continue
            if k in ("AI Limits","Total Revenue"):
                group=AI if k=="AI Limits" else FINANCE
                rows=[s+"   "+str(cache[s]["value"]) for s in group if s in cache and "value" in cache[s]]
                summary=dict(value=str(len(rows))+" linked",rows=rows)
                if k=="Total Revenue":
                    amounts=[cache[s] for s in group if s in config and "amount" in cache.get(s,{})]
                    currencies={v["currency"] for v in amounts}
                    if len(currencies)==1:
                        summary.update(value=f"{sum(v['amount'] for v in amounts):,.2f} {currencies.pop()}",detail="Last 30 days")
                if summary!=cache.get(k):
                    cache[k]=summary
                    emit(key=k,value=summary)
                continue
            if k not in LOCAL and k not in hardware.KEYS and k!="tokens" and k not in config and k not in DEFAULTS:
                continue
            jobs[k]=pool.submit(read,k,config.get(k,DEFAULTS.get(k,[])),config.get("profiles",[]),actions.pop(k,""))
    pool.shutdown(wait=False,cancel_futures=True)


if __name__=="__main__":
    main()
