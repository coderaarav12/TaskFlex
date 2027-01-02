"""Local desktop OAuth with Google's installed-app client."""
import json
import os
from pathlib import Path
import sys
import win32crypt
from google_auth_oauthlib.flow import InstalledAppFlow
from google.oauth2.credentials import Credentials
from google.auth.transport.requests import Request

scopes = {'Gmail': 'gmail.labels', 'YouTube': 'youtube.readonly',
          'Search Console': 'webmasters.readonly'}

def location(name):
    root = Path(os.environ.get("TASKFLEX_HOME") or Path(os.environ.get("LOCALAPPDATA", Path.home())) / "TaskFlex Next")
    root.mkdir(exist_ok=True, parents=True)
    return root / ('taskflex-' + scopes[name] + '.bin')

def save(name, credentials):
    raw = credentials.to_json().encode('utf8')
    location(name).write_bytes(win32crypt.CryptProtectData(raw, 'TaskFlex', None, None, None, 0))

def access(name):
    raw = win32crypt.CryptUnprotectData(location(name).read_bytes(), None, None, None, 0)[1]
    credentials = Credentials.from_authorized_user_info(json.loads(raw))
    if not credentials.valid:
        credentials.refresh(Request())
        save(name, credentials)
    return credentials.token

def connect(name):
    settings = json.loads(Path('google-desktop.json').read_text(encoding='utf-8-sig'))['installed']
    settings.update(auth_uri='https://accounts.google.com/o/oauth2/auth',
                    token_uri='https://oauth2.googleapis.com/token')
    flow = InstalledAppFlow.from_client_config({'installed': settings},
        ['https://www.googleapis.com/auth/' + scopes[name]], autogenerate_code_verifier=True)
    creds = flow.run_local_server(host='127.0.0.1', port=0, timeout_seconds=150,
        authorization_prompt_message=None, prompt='consent select_account')
    save(name, creds)

if __name__ == '__main__':
    try:
        connect(sys.argv[1])
    except Exception:
        sys.exit(1)
