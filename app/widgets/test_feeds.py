"""Offline adapter tests. Every API response here is a fixture, never shipped as a widget reading."""
import unittest
from unittest.mock import patch
from datetime import timedelta
import feeds

class AdapterTest(unittest.TestCase):
    def check(self,name,response,expected,fields=None):
        with patch.object(feeds,'api',return_value=response) as mock:
            data=feeds.feed(name,fields or ['test','test'])
            self.assertEqual(data['value'],str(expected),name)
            self.assertTrue(mock.called)
    def test_shops(self):
        date=str(feeds.today)
        self.check('Stripe',dict(has_more=False,data=[dict(created=int(feeds.time.time()),paid=True,amount_captured=2500,amount_refunded=100,currency='usd')]),'24.00')
        self.check('Polar',dict(items=[dict(created_at=date,status='paid',currency='usd',total_amount=2500)],pagination={'max_page':1}),'25.00')
        self.check('Dodo Payments',dict(items=[dict(created_at=date,currency='usd',total_amount=2500)]),'25.00')
        self.check('Shopify',dict(data={'orders':{'nodes':[dict(createdAt=date,currentTotalPriceSet=dict(shopMoney=dict(amount='25',currencyCode='USD')))],'pageInfo':dict(hasNextPage=False)}}),'25.00')
        self.check('Paddle',dict(data=[dict(created_at=date,currency_code='USD',details=dict(totals=dict(total='2500')))],meta=dict(pagination=dict(has_more=False))),'25.00')
        self.check('Lemon Squeezy',dict(data=[dict(attributes=dict(created_at=date,currency='USD',status='paid',total=2500))],links={}), '25.00')
        self.check('Gumroad',dict(sales=[dict(created_at=date,currency='usd',price=2500,refunded=False)]),'25.00')
    def test_analytics(self):
        self.check('DataFast Chart',{'data':[{'visitors':4}]},4)
        self.check('Search Console',dict(rows=[dict(clicks=2)]),2)
        self.check('Dub',[dict(clicks=8)],8)
        self.check('Plausible',dict(results=[dict(metrics=[3])]),3)
        self.check('Gmail',dict(messagesUnread=3),3)
        self.check('GitHub',[dict(subject=dict(title='PR'))],1)
        self.check('Resend',dict(data=[dict(last_event='delivered')]),1)
        self.check('Linear',dict(data=dict(viewer=dict(assignedIssues=dict(nodes=[])))),0)
        self.check('Supabase',dict(status='ACTIVE',name='demo',region='asia'),'ACTIVE')
    def test_social(self):
        self.check('Instagram',dict(username='a',followers_count=23),23)
        self.check('TikTok',dict(data=dict(user=dict(follower_count=3,display_name='name'))),3)
        self.check('YouTube',dict(items=[dict(statistics=dict(subscriberCount='55',viewCount='140'),snippet=dict(title='channel'))]),55)
        self.check('X Profile',dict(data=dict(public_metrics=dict(followers_count=4,tweet_count=3))),4)
    def test_ai(self):
        self.check('DeepSeek Balance',dict(balance_infos=[dict(total_balance='123',currency='USD')]),123)
        self.check('Grok Usage',dict(total=dict(val='1500')),'$15.00')
        self.check('GLM Usage',dict(data=dict(limits=[dict(type='Tokens',percentage=42)])),'42% used')
        self.check('Cursor Usage',dict(teamMemberSpend=[dict(email='test',spendCents=125)]),'$1.25')
        for name in ['Grok Usage','Claude Usage','Claude Plan Usage','OpenCode Usage','OpenCode Plan Usage','Gemini Usage','ChatGPT Usage']:
            self.check(name,dict(value='13%',detail='Remaining'),'13%',['https://example.org'])
    def test_calendar(self):
        day=(feeds.today+timedelta(days=1)).strftime('%Y%m%d')
        ics=f'BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:TaskFlex\r\nBEGIN:VEVENT\r\nUID:test\r\nDTSTART;VALUE=DATE:{day}\r\nSUMMARY:Check\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n'
        self.check('Calendar',ics.encode(),'Check',['https://example.org'])
    def test_pi(self):
        import tempfile, json, os
        from pathlib import Path
        from datetime import datetime, timezone
        with tempfile.TemporaryDirectory() as folder, patch.dict(os.environ,PI_CODING_AGENT_DIR=folder):
            root=Path(folder)/'sessions'/'project'
            root.mkdir(parents=True)
            now=datetime.now(timezone.utc)
            def item(role,days):
                return json.dumps(dict(type='message',timestamp=(now-timedelta(days=days)).isoformat(),
                    message=dict(role=role,usage=dict(input=37,output=5,cacheRead=80))))
            (root/'one.jsonl').write_text('\n'.join([item('assistant',0),'{"usage":',item('user',0),
                                                       item('assistant',8),item('assistant',4)]))
            data=feeds.run(dict(name='Pi Usage',fields=[]))
            self.assertEqual(data['value'],'84')
            self.assertEqual(data['points'][-1],42)
    def test_secrets(self):
        with patch.object(feeds,'api',side_effect=ValueError('secret')):
            self.assertNotIn('secret',str(feeds.run(dict(name='Gmail',fields=['secret']))))
if __name__=='__main__':unittest.main()
