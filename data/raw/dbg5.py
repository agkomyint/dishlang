import json, sys
sys.path.insert(0, r'D:\dishlang\data')
import build

c = json.load(open(r'D:\dishlang\data\raw\articles.json', encoding='utf-8'))
want = {"AD", "GT", "IN", "GE", "DK", "DE", "CY", "MC", "MN", "KN", "ML", "AU", "AG", "BB",
        "SV", "GY", "HT", "IQ", "OM", "ME"}
for iso, name, cat, desc, src, conf, title, ings in build.DISHES:
    if iso in want:
        h = build._norm(c.get(title) or "")
        print("=" * 12, iso, name, "|", title)
        print(h[:650])
        print()
