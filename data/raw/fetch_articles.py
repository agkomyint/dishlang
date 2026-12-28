"""Fetch + cache Wikipedia article wikitext. Usage: fetch_articles.py titles.txt"""
import json, os, re, sys, time, urllib.parse, urllib.request
from concurrent.futures import ThreadPoolExecutor

CACHE = r'D:\dishlang\data\raw\articles.json'
API = "https://en.wikipedia.org/w/api.php"
UA = {"User-Agent": "dishlang-dataset-builder/1.0 (research; contact: local)"}


def load():
    if os.path.exists(CACHE):
        with open(CACHE, encoding='utf-8') as f:
            return json.load(f)
    return {}


def save(d):
    tmp = CACHE + '.tmp'
    with open(tmp, 'w', encoding='utf-8') as f:
        json.dump(d, f, ensure_ascii=False)
    os.replace(tmp, CACHE)


def fetch_one(title, tries=4):
    q = {"action": "query", "prop": "revisions", "rvprop": "content",
         "rvslots": "main", "format": "json", "formatversion": "2",
         "titles": title, "redirects": "1"}
    url = API + "?" + urllib.parse.urlencode(q)
    for attempt in range(tries):
        try:
            req = urllib.request.Request(url, headers=UA)
            with urllib.request.urlopen(req, timeout=45) as r:
                d = json.loads(r.read().decode('utf-8'))
            pages = d.get('query', {}).get('pages', [])
            if not pages:
                return title, None
            p = pages[0]
            if 'missing' in p:
                return title, None
            revs = p.get('revisions')
            if not revs:
                return title, None
            return title, revs[0]['slots']['main']['content']
        except Exception as e:
            if attempt == tries - 1:
                print('ERR', title, e, file=sys.stderr)
                return title, None
            time.sleep(2.0 * (attempt + 1))


def fetch_many(titles, workers=3):
    cache = load()
    todo = [t for t in dict.fromkeys(titles) if not cache.get(t)]
    print('cached', len(set(titles)) - len(todo), 'to fetch', len(todo))
    if todo:
        with ThreadPoolExecutor(max_workers=workers) as ex:
            for title, text in ex.map(fetch_one, todo):
                cache[title] = text
        save(cache)
    return cache


if __name__ == '__main__':
    titles = [l.strip() for l in open(sys.argv[1], encoding='utf-8') if l.strip()]
    fetch_many(titles)
