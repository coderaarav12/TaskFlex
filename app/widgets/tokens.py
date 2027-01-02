"""Local token counters. Only aggregate numbers leave this process."""
import datetime as dt
import json
import os
from pathlib import Path
import sys


def _number(v):
    if type(v) is not int or v < 0:
        raise ValueError()
    return v


def collect(home, today=None):
    today = today or dt.date.today()
    start = today - dt.timedelta(days=6)
    midnight = dt.datetime.combine(start, dt.time()).timestamp()
    bins = {}
    seen = set()
    skipped = 0
    roots = [('Codex', home / '.codex/sessions'),
             ('Claude Code', home / '.claude/projects'),
             ('Pi', home / '.pi/agent/sessions')]
    for provider, folder in roots:
        for path in folder.rglob('*.jsonl'):
            try:
                if path.stat().st_mtime < midnight:
                    continue
                session, prior = path.stem, (0, 0)
                with path.open('rb') as stream:
                    for line in stream:
                        if provider == 'Codex':
                            if b'"token_count"' not in line and b'"session_meta"' not in line:
                                continue
                        elif b'"usage"' not in line:
                            continue
                        try:
                            item = json.loads(line)
                            if provider == 'Codex' and item.get('type') == 'session_meta':
                                session = item['payload']['id']
                                continue
                            stamp = dt.datetime.fromisoformat(item['timestamp']).astimezone()
                            day = (stamp.date() - start).days
                            if provider == 'Codex':
                                payload = item.get('payload') or {}
                                if item.get('type') != 'event_msg' or payload.get('type') != 'token_count':
                                    continue
                                info = payload.get('info') or {}
                                usage = info.get('total_token_usage')
                                if not usage:
                                    continue
                                totals = (_number(usage['input_tokens']), _number(usage['output_tokens']))
                                # Snapshots repeat on rate-limit updates. Cached inputs and
                                # reasoning outputs are already included in these totals.
                                if totals[0] < prior[0] or totals[1] < prior[1]:
                                    continue
                                inp, out = totals[0] - prior[0], totals[1] - prior[1]
                                prior = totals
                                identity = (session, totals)
                            else:
                                msg = item.get('message') or {}
                                if msg.get('role') != 'assistant' or not msg.get('usage'):
                                    continue
                                u = msg['usage']
                                if provider == 'Claude Code':
                                    inp = _number(u['input_tokens']) + _number(u.get('cache_read_input_tokens', 0)) + _number(u.get('cache_creation_input_tokens', 0))
                                    out = _number(u['output_tokens'])
                                else:
                                    inp = _number(u['input']) + _number(u.get('cacheRead', 0)) + _number(u.get('cacheWrite', 0))
                                    out = _number(u['output'])
                                identity = msg.get('id') or item.get('uuid') or (session, item.get('id') or stamp)
                            key = provider, identity
                            if not 0 <= day < 7 or key in seen:
                                continue
                            seen.add(key)
                            pair = bins.setdefault(provider, [[0, 0] for _ in range(7)])[day]
                            pair[0] += inp
                            pair[1] += out
                        except (TypeError, KeyError, ValueError, OverflowError, AttributeError):
                            continue
            except OSError:
                skipped += 1
    return dict(days=[(start + dt.timedelta(i)).strftime('%a') for i in range(7)],
                sources=bins, skipped=skipped)


if __name__ == '__main__':
    print(json.dumps(collect(Path.home())))
