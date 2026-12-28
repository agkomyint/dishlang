import json, sys
sys.path.insert(0, r'D:\dishlang\data')
import build

corpus = build.load_corpus()
for iso, name, cat, desc, src, conf, title, ings in build.DISHES:
    if iso in ("AF", "IQ", "GY", "HT", "ME", "RW"):
        h = corpus.get(title, "")
        print(iso, title, "len", len(h), [i for i in ings if build.verify(i, h)])
