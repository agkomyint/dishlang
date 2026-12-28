import json, sys, unicodedata, re
sys.path.insert(0, r'D:\dishlang\data\raw')
from countries import COUNTRIES

rows = json.load(open(r'D:\dishlang\data\raw\wiki_rows.json', encoding='utf-8'))

def norm(s):
    s = unicodedata.normalize('NFKD', s)
    s = ''.join(c for c in s if not unicodedata.combining(c)).lower()
    s = re.sub(r'^(the|cuisine of|british cuisine)\s*', '', s)
    return re.sub(r'[^a-z ]', '', s).strip()

alias = {'ivory coast': 'cote divoire', 'czech republic': 'czechia', 'korea north': 'north korea',
         'korea south': 'south korea', 'the gambia': 'gambia', 'georgia country': 'georgia',
         'republic of the congo': 'congo', 'british cuisine': 'united kingdom'}
by = {norm(r['country']): r for r in rows}
for iso, name, region in COUNTRIES:
    k = norm(name)
    r = by.get(k) or by.get({v: k for k, v in alias.items()}.get(k, ''), None)
    if r is None:
        for rk, rr in by.items():
            if alias.get(rk, rk) == k:
                r = rr
                break
    if r and r['dish_titles']:
        print(f'{iso}\t{r["dish_display"][0]}\t{r["dish_titles"][0]}')
    else:
        print(f'{iso}\t?\t?')
