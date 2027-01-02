import sys, os, json, re, sqlite3, time, datetime as dt, base64, math, concurrent.futures as futures
from pathlib import Path
from urllib.parse import quote
sys.path.insert(0,str(Path(__file__).parent/'packages'))
import requests
from collections import Counter
today=dt.date.today()
ua="Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131.0.0.0 Safari/537.36"
def api(url,token='',params=None,data=None,headers=None,raw=False):
    h={'User-Agent':ua}
    if token:h['Authorization']='Bearer '+token
    h.update(headers or {})
    r=requests.request('POST' if data is not None else 'GET',url,headers=h,params=params,json=data,timeout=(4,9),allow_redirects=not (token or headers))
    if r.status_code==403 and r.headers.get("X-RateLimit-Remaining")=="0":raise ValueError("Rate limit reached")
    if not r.ok:raise ValueError('HTTP '+str(r.status_code))
    return r.content if raw else r.json()
def result(value,detail='',points=(),rows=()):
    return dict(value=str(value),detail=str(detail),points=list(points),rows=list(rows))
def weather(city):
    match=api('https://geocoding-api.open-meteo.com/v1/search',params={'name':city,'count':1})['results'][0]
    j=api('https://api.open-meteo.com/v1/forecast',params=dict(latitude=match['latitude'],longitude=match['longitude'],timezone='auto',current='temperature_2m,weather_code,wind_speed_10m,precipitation,is_day',daily='temperature_2m_max,temperature_2m_min,sunrise,sunset,weather_code',hourly='temperature_2m,weather_code,is_day'))
    cur,d,h=j['current'],j['daily'],j['hourly']
    n=int(cur['time'][11:13]);c=cur['weather_code']
    condition='Clear' if c==0 else 'Partly cloudy' if c<3 else 'Overcast' if c==3 else 'Fog' if c<50 else 'Drizzle' if c<60 else 'Rain' if c<70 else 'Snow' if c<80 else 'Showers' if c<95 else 'Storm'
    deg=lambda v:f'{round(v)}°'
    temps=[deg(t) for t in h['temperature_2m'][n:n+6]]
    days=[dt.date.fromisoformat(s).strftime('%a')+'   '+deg(lo)+' / '+deg(hi) for s,lo,hi in zip(d['time'],d['temperature_2m_min'],d['temperature_2m_max'])]
    rise=d['sunrise'][0][-5:];sunset=d['sunset'][0][-5:]
    rows=[match['name']+'  ·  '+condition,f"{cur['wind_speed_10m']} km/h   ·   {cur['precipitation']} mm",rise+' ↑     '+sunset+' ↓']+days+[f'{(n+i)%24:02d}:00   {v}' for i,v in enumerate(temps)]
    return dict(result(deg(cur['temperature_2m']),match['name'],h['temperature_2m'][n:n+6],rows),sky=d['weather_code'],hourSky=h['weather_code'][n:n+6],hourDay=h['is_day'][n:n+6],condition=condition,rise=rise,sunset=sunset,temps=temps,days=days,day=cur['is_day'])
def stocks(symbols):
    def one(symbol):
        symbol=quote(symbol.strip().upper(),safe='')
        c=api('https://query1.finance.yahoo.com/v8/finance/chart/'+symbol,params={'interval':'5m','range':'1d'})['chart']['result'][0]
        vals=[v for v in c['indicators']['quote'][0]['close'] if v is not None]
        m=c['meta'];price=m['regularMarketPrice']
        return result(f'{price:,.2f}',m['symbol']+f"   {price/m['chartPreviousClose']-1:+.2%}",vals,[m['currency'],dt.datetime.fromtimestamp(m['regularMarketTime']).strftime('%d %b %H:%M')])
    data=list(futures.ThreadPoolExecutor(3).map(one,symbols.split(',')[:3]))
    out=data[0].copy();out['rows']=[r['detail']+'    '+r['value'] for r in data]+out['rows']
    return out
def local_ai(name):
    home=Path.home()
    if name=='ChatGPT Usage':
        logs=sorted((home/'.codex/sessions').rglob('*.jsonl'),key=lambda f:f.stat().st_mtime,reverse=True)
        for file in logs[:8]:
            with file.open('rb') as f:
                f.seek(max(0,file.stat().st_size-4000000))
                for line in reversed(f.readlines()):
                    if b'"rate_limits"' not in line:continue
                    try:r=json.loads(line)['payload']['rate_limits']
                    except Exception:continue
                    if not r or not r.get('primary'):continue
                    windows=[r[x] for x in ['primary','secondary'] if r.get(x)]
                    def left(x):return 100-float(x['used_percent']) if (x.get('resets_at') or time.time()+1)>time.time() else 100
                    return result(f'{left(windows[0]):g}% left','Codex · latest log',[left(x) for x in windows],[f"{x['window_minutes']/60:g}h   {left(x):g}% left   ·   "+dt.datetime.fromtimestamp(x['resets_at']).strftime('%d %b %H:%M') for x in windows])
    if name=='Pi Usage':
        directory=Path(os.environ.get('PI_CODING_AGENT_DIR') or home/'.pi/agent')/'sessions'
        bins=[0]*7
        now=time.time()
        for path in directory.rglob('*.jsonl'):
            try:
                if path.stat().st_mtime<now-604800:continue
                with path.open(encoding='utf8',errors='replace') as stream:
                    for line in stream:
                        if '"usage"' not in line:continue
                        try:
                            row=json.loads(line)
                            msg=row.get('message') or {}
                            if row.get('type')!='message' or msg.get('role')!='assistant':continue
                            stamp=dt.datetime.fromisoformat(row['timestamp']).timestamp()
                            day=int((now-stamp)//86400)
                            if not 0<=day<7:continue
                            usage=msg['usage']
                            total=int(usage.get('input',0))+int(usage.get('output',0))
                            if total>0:bins[6-day]+=total
                        except (AttributeError,KeyError,ValueError,TypeError,OverflowError):continue
            except OSError:continue
        if sum(bins):return result(f'{sum(bins):,}','Input + output tokens · 7 days',bins,
                                    [f'24 hours    {bins[-1]:,}',f'7 days    {sum(bins):,}'])
        raise ValueError('No local usage')
    if name.startswith('OpenCode'):
        db=home/'.local/share/opencode/opencode.db'
        if db.exists():
            with sqlite3.connect(db.as_uri()+'?mode=ro',uri=True) as con:
                rows=con.execute("select session_id,time_created,json_extract(data,'$.tokens.input'),json_extract(data,'$.tokens.output'),json_extract(data,'$.modelID') from message where json_extract(data,'$.role')='assistant' order by time_created desc limit 5000").fetchall()
                if rows:
                    count=Counter()
                    for session,ts,i,o,m in rows:
                        if (ts/1000>time.time()-604800 if 'Plan' in name else session==rows[0][0]):count[m]+=(i or 0)+(o or 0)
                    return result(f'{sum(count.values()):,}', 'Tokens · '+('7 days' if 'Plan' in name else 'last session'),list(count.values()),[f'{k}    {v:,}' for k,v in count.most_common()])
    if name.startswith('Claude') or name.startswith('Gemini'):
        gem=name.startswith('Gemini')
        files=(home/'.gemini/tmp').rglob('session-*.json') if gem else (home/'.claude/projects').rglob('*.jsonl')
        bins=[0]*7;last=0;seen=set()
        for path in files:
            if path.stat().st_mtime<time.time()-604800:continue
            try:
                with path.open(encoding='utf8') as f:
                    for row in (json.load(f)['messages'] if gem else (json.loads(l) for l in f if '"usage"' in l)):
                        if not row.get('timestamp'):continue
                        t=dt.datetime.fromisoformat(row['timestamp']).timestamp();day=int((time.time()-t)//86400)
                        if not 0<=day<7:continue
                        msg=row.get('message',{});uid=msg.get('id') or row.get('id')
                        if uid and uid in seen:continue
                        seen.add(uid);u=msg.get('usage',{})
                        tokens=row.get('tokens',{}).get('total',0) if gem else u.get('input_tokens',0)+u.get('output_tokens',0)
                        bins[6-day]+=tokens
                        if time.time()-t<18000:last+=tokens
            except Exception:continue
        if sum(bins):return result(f"{sum(bins) if 'Plan' in name else last:,}",'Tokens · '+('7 days' if 'Plan' in name else '5 hours'),bins,[f'5 hours    {last:,}',f'7 days    {sum(bins):,}'])
    raise ValueError("No local usage")
def calendar(url):
    import icalendar,recurring_ical_events
    if not url.startswith('https://'):raise ValueError('HTTPS required')
    events=recurring_ical_events.of(icalendar.Calendar.from_ical(api(url,raw=True))).between(today,today+dt.timedelta(days=31))
    rows=[]
    for ev in events:
        d=ev.decoded('dtstart')
        if isinstance(d,dt.datetime):
            d=d.astimezone()
            if d<dt.datetime.now().astimezone():continue
            stamp=d.strftime('%Y-%m-%d %H:%M')
        else:stamp=d.isoformat()
        rows.append(stamp+'    '+str(ev.get('summary','Event')))
    rows.sort()
    return result(rows[0].split('    ')[1] if rows else 'No events',rows[0].split('    ')[0] if rows else 'Next 31 days',[],rows[:250])
def audio(name,action):
    import comtypes
    comtypes.CoInitialize()
    from pycaw.pycaw import AudioUtilities as au
    device=au.GetSpeakers() if name=='Audio Output' else au.CreateDevice(au.GetMicrophone())
    vol=device.EndpointVolume
    if action=='toggle':vol.SetMute(not vol.GetMute(),None)
    if action.isdigit():vol.SetMasterVolumeLevelScalar(max(0,min(100,int(action)))/100,None)
    level=round(vol.GetMasterVolumeLevelScalar()*100)
    return result('Muted' if vol.GetMute() else f'{level}%',device.FriendlyName,[level])


def revenue(name,token,store):
    since=(today-dt.timedelta(days=29)).isoformat()
    pages=0;currency=None;bins=[0.0]*30
    def add(date,amount,ccy):
        nonlocal currency
        day=dt.datetime.fromtimestamp(date).date() if isinstance(date,int) else dt.date.fromisoformat(date[:10])
        idx=(today-day).days
        if not 0<=idx<30:return
        if currency and currency!=ccy.upper():raise ValueError('Mixed currencies')
        currency=ccy.upper()
        bins[29-idx]+=float(amount)
    def money(v,ccy):return float(v)/(1 if ccy.upper() in 'JPY KRW VND CLP ISK XOF XAF RWF UGX BIF DJF GNF KMF MGA PYG VUV XPF'.split() else 100)
    cursor=None
    for page in range(1,21):
        if name=='Stripe':
            j=api('https://api.stripe.com/v1/charges',token,{'limit':100,'created[gte]':int(dt.datetime.fromisoformat(since).timestamp()),'starting_after':cursor})
            for x in j['data']:
                if x['paid']:add(x['created'],money(x['amount_captured']-x['amount_refunded'],x['currency']),x['currency'])
            if not j['has_more']:break
            cursor=j['data'][-1]['id']
        elif name=='Polar':
            j=api('https://api.polar.sh/v1/orders/',token,{'limit':100,'page':page,'start_date':since+'T00:00:00Z'})
            for x in j['items']:
                if x.get('paid') or x.get('status') in ('paid','partially_refunded'):add(x['created_at'],money(x['total_amount']-(x.get('refunded_amount') or 0),x['currency']),x['currency'])
            if page>=j['pagination']['max_page']:break
        elif name=='Dodo Payments':
            j=api('https://live.dodopayments.com/payments',token,{'page_size':100,'page_number':page-1,'created_at_gte':since+'T00:00:00Z','status':'succeeded'})
            for x in j['items']:add(x['created_at'],money(x['total_amount'],x['currency']),x['currency'])
            if len(j['items'])<100:break
        elif name=='Shopify':
            if not re.fullmatch('[a-z0-9-]+',store):raise ValueError('Enter shop subdomain')
            q='query($after:String){orders(first:100,after:$after,query:"created_at:>='+since+' financial_status:paid,partially_refunded"){nodes{createdAt currentTotalPriceSet{shopMoney{amount currencyCode}}} pageInfo{hasNextPage endCursor}}}'
            j=api('https://'+store+'.myshopify.com/admin/api/2026-10/graphql.json',data={'query':q,'variables':{'after':cursor}},headers={'X-Shopify-Access-Token':token})['data']['orders']
            for x in j['nodes']:
                m=x['currentTotalPriceSet']['shopMoney'];add(x['createdAt'],m['amount'],m['currencyCode'])
            if not j['pageInfo']['hasNextPage']:break
            cursor=j['pageInfo']['endCursor']
        elif name=='Lemon Squeezy':
            j=api('https://api.lemonsqueezy.com/v1/orders',token,{'page[size]':100,'page[number]':page,'sort':'-createdAt'},headers={'Accept':'application/vnd.api+json'})
            old=False
            for row in j['data']:
                x=row['attributes'];old=x['created_at'][:10]<since
                if x['status'] in ('paid','partial_refund'):add(x['created_at'],money(x['total']-(x.get('refunded_amount') or 0),x['currency']),x['currency'])
            if old or not j['links'].get('next'):break
        elif name=='Gumroad':
            j=api('https://api.gumroad.com/v2/sales',token,{'after':since,'page_key':cursor})
            for x in j['sales']:
                if not x['refunded'] and not x.get('chargebacked'):add(x['created_at'],money(x['price'],x['currency']),x['currency'])
            cursor=j.get('next_page_key')
            if not cursor:break
        elif name=='Paddle':
            j=api('https://api.paddle.com/transactions',token,{'per_page':30,'status':'completed','created_at[GTE]':since+'T00:00:00Z','after':cursor})
            for x in j['data']:add(x['created_at'],money(x['details']['totals']['total'],x['currency_code']),x['currency_code'])
            if not j['meta']['pagination']['has_more']:break
            cursor=j['data'][-1]['id']
        else:raise ValueError('Unknown shop')
    else:raise ValueError('Too many pages')
    return dict(result(f'{sum(bins):,.2f}',(currency or '')+' · 30 days',bins,[name+' · order volume',since+' through '+today.isoformat()]),currency=currency or '',amount=sum(bins))
def feed(name,fields,action=''):
    f,t,extra=(fields+['','',''])[:3]
    google=f=='@google' and name in ('YouTube','Gmail','Search Console')
    if google:
        from google_login import access
        t=access(name)
        if name=='Gmail':f=t
        if name=='Search Console':
            sites=api('https://searchconsole.googleapis.com/webmasters/v3/sites',t)['siteEntry']
            f=next(s['siteUrl'] for s in sites if s['permissionLevel']!='siteUnverifiedUser')
    user=quote(f,safe='')
    if name=='Weather':return weather(f)
    if name in ('Stock Chart','Stock Watchlist'):return stocks(f)
    if name=='Crypto':
        data=api('https://api.binance.com/api/v3/klines',params={'symbol':f.upper(),'interval':'1h','limit':25})
        vals=[float(x[4]) for x in data]
        return result(f'{vals[-1]:,.6f}'.rstrip('0').rstrip('.'),f.upper()+f'   {vals[-1]/vals[0]-1:+.2%}',vals)
    if name=='Currency':
        a,b=f.upper().split('/')
        j=api('https://api.frankfurter.app/latest',params={'from':a,'to':b})
        return result(f"{float(t)*j['rates'][b]:,.3f} "+b,t+' '+a,[ ],[j['date']])
    if name in ('Microphone','Audio Output'):return audio(name,action)
    if name=='Calendar':
        feeds=[calendar(u) for u in fields[:3] if u]
        events=sorted(set(row for feed in feeds for row in feed['rows']))
        return result(events[0].split('    ',1)[1] if events else 'No events','Next 31 days',[],events)
    if name in ('Pi Usage','ChatGPT Usage','Claude Usage','Claude Plan Usage','Gemini Usage','OpenCode Plan Usage','OpenCode Usage') and not f:return local_ai(name)
    if name in ('Pi Usage','Claude Usage','Claude Plan Usage','ChatGPT Usage','Gemini Usage','OpenCode Plan Usage','OpenCode Usage','Grok Usage') and (name!='Grok Usage' or f.startswith('https://')):
        if not f.startswith('https://'):raise ValueError('HTTPS required')
        data=api(f,t)
        return result(data['value'],data.get('detail','Usage'),data.get('points',[]),data.get('rows',[]))
    if name=='Grok Usage' and not f.startswith('https://'):
        j=api('https://management-api.x.ai/v1/billing/teams/'+user+'/prepaid/balance',t)
        return result('$%.2f'%(float(j['total']['val'])/100),'xAI API · prepaid')
    if name=='GLM Usage':
        j=api('https://api.z.ai/api/monitor/usage/quota/limit',f)['data']['limits']
        return result(str(j[0]['percentage'])+'% used','Z.ai',[],[x['type']+'    '+str(x['percentage'])+'% used' for x in j])
    if name=='Cursor Usage':
        h={'Authorization':'Basic '+base64.b64encode((f+':').encode()).decode()}
        j=api('https://api.cursor.com/teams/spend',headers=h,data={'searchTerm':t,'page':1,'pageSize':100})
        member=next(x for x in j['teamMemberSpend'] if x['email'].lower()==t.lower())
        return result('$%.2f'%(member['spendCents']/100),'Current cycle')
    if name=='DeepSeek Balance':
        j=api('https://api.deepseek.com/user/balance',f)['balance_infos'][0]
        return result(j['total_balance'],j['currency'])
    if name in ['Stripe','Polar','Paddle','Shopify','Gumroad','Dodo Payments','Lemon Squeezy']:return revenue(name,f,t)
    if name=='GitHub':
        j=api('https://api.github.com/notifications',f,{'per_page':100})
        return result(str(len(j))+('+' if len(j)==100 else ''),'Unread',[],[x['subject']['title'] for x in j[:12]])
    if name=='GitHub Overview':
        j=api('https://api.github.com/users/'+user,t)
        p=api('https://api.github.com/search/issues',t,{'q':'is:open is:pr author:'+f,'per_page':1})
        repos=api('https://api.github.com/users/'+user+'/repos',t,{'per_page':100})
        return result(str(sum(x['stargazers_count'] for x in repos))+' ★',f,[],[str(j['followers'])+' followers',str(p['total_count'])+' open PRs',str(j['public_repos'])+' public repos','Stars from first 100 repos'])
    if name=='GitHub Activity':
        if t:
            q='query($name:String!){user(login:$name){contributionsCollection{contributionCalendar{weeks{contributionDays{contributionCount}}}}}}'
            weeks=api('https://api.github.com/graphql',t,data={'query':q,'variables':{'name':f}})['data']['user']['contributionsCollection']['contributionCalendar']['weeks']
            values=[d['contributionCount'] for w in weeks for d in w['contributionDays']]
        else:
            html=api('https://github.com/users/'+user+'/contributions',raw=True).decode()
            values=[int(v.replace(',','')) if v!='No' else 0 for v in re.findall(r'>(No|[\d,]+) contributions? on ',html)]
        if not values:raise ValueError('Token needed')
        streak=0
        for v in reversed(values if values[-1] else values[:-1]):
            if not v:break
            streak+=1
        return result(sum(values),f,values[-91:],[f'{streak} day streak',f'{sum(values[-7:])} this week'])
    if name=='LeetCode Stats':
        q='query($username:String!){matchedUser(username:$username){submitStats{acSubmissionNum{difficulty count}} userCalendar{streak submissionCalendar}}}'
        j=api('https://leetcode.com/graphql',data={'query':q,'variables':{'username':f}})['data']['matchedUser']
        nums=j['submitStats']['acSubmissionNum']
        counts={dt.datetime.fromtimestamp(int(k),dt.timezone.utc).date():v for k,v in json.loads(j['userCalendar'].get('submissionCalendar') or '{}').items()}
        return result(nums[0]['count'],'Solved · '+f,[counts.get(today-dt.timedelta(days=d),0) for d in reversed(range(63))],[x['difficulty']+'   '+str(x['count']) for x in nums]+[str(j['userCalendar']['streak'])+' day streak'])
    if name=='Gmail':
        j=api('https://gmail.googleapis.com/gmail/v1/users/me/labels/INBOX',f)
        return result(j['messagesUnread'],'Unread inbox')
    if name=='X Profile':
        j=api('https://api.x.com/2/users/by/username/'+user,t,{'user.fields':'public_metrics'})['data']['public_metrics']
        return result(j['followers_count'],'@'+f,[],[str(j['tweet_count'])+' posts'])
    if name=='TikTok':
        j=api('https://open.tiktokapis.com/v2/user/info/',f,{'fields':'display_name,follower_count'})['data']['user']
        return result(j['follower_count'],j['display_name'])
    if name=='Instagram':
        j=api('https://graph.instagram.com/me',f,{'fields':'username,followers_count'})
        return result(j['followers_count'],j['username'])
    if name=='YouTube':
        j=api('https://www.googleapis.com/youtube/v3/channels',t if google else '',params={'part':'statistics,snippet',**({'mine':'true'} if google else {'id':f,'key':t})})['items'][0]
        return result(j['statistics']['subscriberCount'],j['snippet']['title'],[],[j['statistics']['viewCount']+' views'])
    if name=='Linear':
        key={'Authorization':f}
        q='{viewer{assignedIssues(first:50,filter:{state:{type:{nin:["completed","canceled"]}}}){nodes{identifier title state{name}}}}}'
        rows=api('https://api.linear.app/graphql',headers=key,data={'query':q})['data']['viewer']['assignedIssues']['nodes']
        return result(len(rows),'Open · first 50',[],[r['identifier']+'  '+r['title'] for r in rows])
    if name=='Resend':
        data=api('https://api.resend.com/emails',f,{'limit':100})['data']
        return result(len(data),'Latest sends',[],[str(sum(x['last_event']=='delivered' for x in data))+' delivered'])
    if name=='Supabase':
        j=api('https://api.supabase.com/v1/projects/'+user,t)
        return result(j['status'],j['name'],[],[j['region']])
    if name=='Search Console':
        j=api('https://searchconsole.googleapis.com/webmasters/v3/sites/'+user+'/searchAnalytics/query',t,data={'startDate':str(today-dt.timedelta(days=28)),'endDate':str(today-dt.timedelta(days=1)),'dimensions':['date']})
        v=[x['clicks'] for x in j.get('rows',[])]
        return result(int(sum(v)),'Clicks · 28 days',v)
    if name=='Plausible':
        j=api('https://plausible.io/api/v2/query',t,data={'site_id':f,'metrics':['visitors'],'date_range':'7d','dimensions':['time:day']})
        v=[x['metrics'][0] for x in j['results']]
        return result(sum(v),'Daily visitors · 7d',v)
    if name=='Dub':
        j=api('https://api.dub.co/analytics',f,{'event':'clicks','groupBy':'timeseries','interval':'7d'})
        v=[x['clicks'] for x in j]
        return result(sum(v),'Clicks · 7 days',v)
    if name=='DataFast Chart':
        j=api('https://datafa.st/api/v1/analytics/timeseries',f,{'startAt':str(today-dt.timedelta(days=13)),'endAt':str(today),'fields':'visitors','interval':'day'})
        v=[x['visitors'] for x in (j['data'] if isinstance(j,dict) else j)]
        return result(sum(v),'Daily visitors · 14d',v)
    raise ValueError('Unknown source')
def run(req):
    if req['name']=='ChatGPT Usage' and 'profiles' in req:
        from profiles import accounts,read
        if not any(req['fields']):
            return accounts(req['profiles'])
        main=run(dict(name=req['name'],fields=req['fields']))
        with futures.ThreadPoolExecutor(6) as pool:
            return dict(main,accounts=list(pool.map(read,req['profiles'])))
    try:return feed(req['name'],req['fields'],req.get('action',''))
    except requests.RequestException:return {'error':'Network error'}
    except Exception as e:
        msg=str(e)
        return {'error':msg if msg in ('Rate limit reached','No local usage','Mixed currencies','Token needed','HTTPS required','Too many pages','Enter shop subdomain') or re.fullmatch('HTTP [0-9]+',msg) else 'Check connection'}
if __name__=='__main__':
    reqs=json.loads(sys.stdin.buffer.read().decode('utf-8-sig'))
    with futures.ThreadPoolExecutor(6) as pool:
        jobs=[run(r) if r["name"] in ("Microphone","Audio Output") else pool.submit(run,r) for r in reqs]
        print(json.dumps([j if isinstance(j,dict) else j.result() for j in jobs],allow_nan=False))

