import json, sys
sys.path.insert(0, r'D:\dishlang\data')
import build

c = json.load(open(r'D:\dishlang\data\raw\articles.json', encoding='utf-8'))
titles = ["Kabuli palaw", "Mountain chicken", "Ruisleipä", "Micronesian cuisine", "Guyanese pepperpot",
          "Griot (food)", "Masgouf", "Dumboy", "Njeguški pršut", "Humpback grouper", "Namibian cuisine",
          "Tuwon shinkafa", "Shuwa", "Palauan cuisine", "Isombe", "Solomon Islands cuisine",
          "Samoan cuisine", "Panipopo"]
for t in titles:
    h = build._norm(c.get(t) or "")
    print("=" * 20, t, len(h))
    print(h[:900])
    print()
