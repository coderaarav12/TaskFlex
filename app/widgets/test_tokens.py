"""All token records are synthetic. No personal log directories are used."""
import datetime as dt
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from tokens import collect


class TokenTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.home = Path(tmp.name)
        self.today = dt.date.today()
        self.codex = '.codex/sessions/test.jsonl'

    def stamp(self, ago):
        day = self.today - dt.timedelta(days=ago)
        return dt.datetime.combine(day, dt.time(0, 5)).astimezone(dt.timezone.utc).isoformat()

    def save(self, filename, *records):
        path = self.home / filename
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(''.join(json.dumps(r) + '\n' for r in records) + '{"usage":', encoding='utf-8')

    def count(self, ago, inp, out):
        totals = dict(input_tokens=inp, output_tokens=out, cached_input_tokens=5, reasoning_output_tokens=1)
        return dict(timestamp=self.stamp(ago), type='event_msg', payload=dict(type='token_count', info=dict(total_token_usage=totals)))

    def test_prior_and_repeated_snapshots(self):
        records = [dict(type='session_meta',payload=dict(id='session1')),self.count(7,50,3),self.count(6,100,6),
                   self.count(1,140,12),self.count(0,140,12),self.count(0,185,18)]
        self.save(self.codex,*records)
        self.save('.codex/sessions/subdir/duplicate.jsonl',*records)
        result=collect(self.home,self.today)
        self.assertEqual(result['sources']['Codex'],[[50,3],[0,0],[0,0],[0,0],[0,0],[40,6],[45,6]])
        self.assertEqual(len(result['days']),7)

    def test_claude_and_pi_cache(self):
        def record(usage):
            return dict(timestamp=self.stamp(0),message=dict(role='assistant',id='msg1',usage=usage,content='fixture text'))
        m=record(dict(input_tokens=13,output_tokens=3,cache_read_input_tokens=8,cache_creation_input_tokens=5))
        self.save('.claude/projects/p/log.jsonl',m,m)
        self.save('.pi/agent/sessions/demo.jsonl',record(dict(input=21,output=6,cacheRead=9,cacheWrite=12)))
        result=collect(self.home,self.today)
        self.assertEqual(result['sources']['Claude Code'][-1],[26,3])
        self.assertEqual(result['sources']['Pi'][-1],[42,6])
        self.assertNotIn('fixture text',json.dumps(result))

    def test_missing_and_zero(self):
        self.assertEqual(collect(self.home)['sources'],{})
        self.save(self.codex,self.count(1,-2,0),self.count(0,0,0))
        self.assertEqual(collect(self.home)['sources']['Codex'],[[0,0]]*7)

    def test_unreadable(self):
        self.save(self.codex,self.count(0,80,3))
        with patch.object(Path,'open',side_effect=PermissionError):
            result=collect(self.home)
        self.assertEqual(result['skipped'],1)
        self.assertEqual(result['sources'],{})


if __name__ == '__main__':
    unittest.main()
