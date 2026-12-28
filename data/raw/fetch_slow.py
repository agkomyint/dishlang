import json, sys, time, urllib.parse, urllib.request
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, r'D:\dishlang\data\raw')
import fetch_articles as fa

# gentler sequential fetch with long backoff on 429
titles = [l.strip() for l in open(sys.argv[1], encoding='utf-8') if l.strip()]
cache = fa.load()
todo = [t for t in dict.fromkeys(titles) if not cache.get(t)]
print('to fetch', len(todo), flush=True)
ok = fail = 0
for i, t in enumerate(todo, 1):
    for attempt in range(6):
        try:
            q = {"action": "query", "prop": "revisions", "rvprop": "content",
                 "rvslots": "main", "format": "json", "formatversion": "2",
                 "titles": t, "redirects": "1"}
            url = fa.API + "?" + urllib.parse.urlencode(q)
            req = urllib.request.Request(url, headers=fa.UA)
            with urllib.request.urlopen(req, timeout=45) as r:
                d = json.loads(r.read().decode('utf-8'))
            pages = d.get('query', {}).get('pages', [])
            text = None
            if pages and 'missing' not in pages[0] and pages[0].get('revisions'):
                text = pages[0]['revisions'][0]['slots']['main']['content']
            cache[t] = text
            if text:
                ok += 1
            else:
                fail += 1
                print('MISSING', t, flush=True)
            break
        except Exception as e:
            code = getattr(e, 'code', None)
            wait = 15 if code == 429 else 2 * (attempt + 1)
            if attempt == 5:
                print('FAIL', t, e, flush=True)
                fail += 1
            else:
                time.sleep(wait)
    if i % 10 == 0:
        fa.save(cache)
        print('...', i, 'ok', ok, 'fail', fail, flush=True)
    time.sleep(0.7)
fa.save(cache)
print('done ok', ok, 'fail', fail)
