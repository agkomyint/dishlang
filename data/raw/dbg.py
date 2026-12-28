import json, sys
sys.path.insert(0, r'D:\dishlang\data')
import build

c = json.load(open(r'D:\dishlang\data\raw\articles.json', encoding='utf-8'))
for t in ["Cachupa", "Isombe", "Bariis iskukaris"]:
    h = build._norm(c[t])
    print("=" * 30, t, len(h))
    print(h[:1500])
    print()
