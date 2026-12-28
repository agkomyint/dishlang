import json, sys, time, urllib.parse, urllib.request
sys.path.insert(0, r'D:\dishlang\data\raw')
import fetch_articles as fa

queries = ["Caldo de mancarra", "Fettuccine alla papalina", "Kapana Namibian grilled meat",
           "Njeguski prsut", "Panipopo Samoan", "Pepian Guatemalan", "Shisa nyama Eswatini",
           "Vepro knedlo zelo Czech roast pork dumplings", "Comorian cuisine"]
for q in queries:
    params = {"action": "query", "list": "search", "srsearch": q, "format": "json",
              "formatversion": "2", "srlimit": "5"}
    url = fa.API + "?" + urllib.parse.urlencode(params)
    req = urllib.request.Request(url, headers=fa.UA)
    try:
        with urllib.request.urlopen(req, timeout=30) as r:
            d = json.loads(r.read().decode('utf-8'))
        hits = [h["title"] for h in d["query"]["search"]]
        print(q, "->", hits)
    except Exception as e:
        print(q, "ERR", e)
    time.sleep(1.0)
