import sys, time
sys.path.insert(0, r'D:\dishlang\data\raw')
from fetch_articles import fetch_one, load, save

titles = [l.strip() for l in open(sys.argv[1], encoding='utf-8') if l.strip()]
cache = load()
missing = [t for t in dict.fromkeys(titles) if not cache.get(t)]
print('missing', missing)
for t in missing:
    title, text = fetch_one(t, tries=5)
    print(t, 'ok' if text else 'FAIL', len(text or ''))
    if text:
        cache[title] = text
    save(cache)
    time.sleep(1.0)
