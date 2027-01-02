import unittest
from unittest.mock import patch
from pathlib import Path
from tempfile import TemporaryDirectory
import profiles

class Accounts(unittest.TestCase):
    def test_isolation(self):
        def fake(key):
            if key=='offline':
                raise TimeoutError()
            return {'primary':{'usedPercent':0 if key=='work' else 100,'windowDurationMins':300},
                    'secondary':{'usedPercent':24,'windowDurationMins':10080}}
        with patch.object(profiles,'snapshot',fake):
            data=profiles.accounts(['offline','work'])
        self.assertEqual(data['points'],[0,76])
        self.assertEqual(data['windows'],['5h','Weekly'])
        first,second=data['accounts']
        self.assertIn('error',first)
        self.assertNotIn('points',first)
        self.assertEqual(second['profile'],'work')
        self.assertEqual(second['points'],[100,76])

    def test_identity(self):
        with patch.object(profiles,'snapshot',side_effect=lambda k:dict(email=k+'@example.com',primary=None if k else dict(usedPercent=15))):
            data=profiles.accounts(['work'])
            self.assertEqual(data['email'],'@example.com')
            self.assertEqual(data['accounts'][0]['email'],'work@example.com')
            self.assertIn('error',data['accounts'][0])
    def test_separate_homes(self):
        with TemporaryDirectory() as d, patch.object(profiles,'ROOT',Path(d)):
            a=profiles.context('a'*32,True)
            b=profiles.context('b'*32,True)
            self.assertNotEqual(a['env']['CODEX_HOME'],b['env']['CODEX_HOME'])
            self.assertEqual(a['cwd'],Path(a['env']['CODEX_HOME']))
            self.assertRaises(ValueError,profiles.context,'..',True)
            self.assertRaises(FileNotFoundError,profiles.context,'c'*32)
            self.assertNotIn('OPENAI_API_KEY',a['env'])

    def test_legacy_home_does_not_move_or_override_new_profile(self):
        with TemporaryDirectory() as temp:
            local=Path(temp)
            key='c'*32
            previous=local/'TaskFlex'/'profiles'
            current=local/'TaskFlex Next'/'profiles'
            (previous/key).mkdir(parents=True)
            (previous/key/'config.toml').write_text('')
            with patch.object(profiles,'ROOT',current):
                self.assertRaises(FileNotFoundError,profiles.context,key)
                profiles.context(key,True)
                self.assertEqual(profiles.context(key)['cwd'],current/key)
                self.assertTrue((previous/key/'config.toml').is_file())

    def test_missing_windows(self):
        self.assertRaises(ValueError,profiles.format_limits,{})
        self.assertRaises(ValueError,profiles.format_limits,{'primary':{'usedPercent':-1}})
        self.assertEqual(profiles.format_limits({'secondary':{'usedPercent':100}})['points'],[0])

if __name__=='__main__':
    unittest.main()
