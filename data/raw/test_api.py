import re, json, urllib.request, urllib.parse, time

API = "https://en.wikipedia.org/w/api.php"

def fetch(titles):
    q = {
        "action": "query", "prop": "extracts", "explaintext": "1",
        "format": "json", "formatversion": "2", "exlimit": "max",
        "titles": "|".join(titles), "redirects": "1",
    }
    url = API + "?" + urllib.parse.urlencode(q)
    req = urllib.request.Request(url, headers={"User-Agent": "dishlang-research/0.1 (dataset build)"})
    with urllib.request.urlopen(req, timeout=40) as r:
        d = json.loads(r.read().decode("utf-8"))
    return d

t0 = time.time()
d = fetch(["Poutine", "Feijoada", "Ema datshi", "Couscous", "Kimchi"])
print("elapsed", round(time.time() - t0, 2))
for p in d.get("query", {}).get("pages", []):
    print("---", p.get("title"), "len", len(p.get("extract") or ""))
    print((p.get("extract") or "")[:400].replace("\n", " "))
