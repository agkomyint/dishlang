import json, sys, re
sys.path.insert(0, r'D:\dishlang\data')
import build

corpus = build.load_corpus()
c = json.load(open(r'D:\dishlang\data\raw\articles.json', encoding='utf-8'))
for iso, name, cat, desc, src, conf, title, ings in build.DISHES:
    if iso in ("FI", "LR", "SB", "PW", "WS", "NA", "NG", "OM", "DM", "CF", "MH", "FM"):
        h = corpus.get(title, "")
        print(iso, repr(title), "cachekey?", title in c, "len", len(h),
              "verified", [i for i in ings if build.verify(i, h)])
        if len(h) < 50:
            print("   text:", repr((c.get(title) or "")[:100]))
