import json, sys, unicodedata, re
sys.path.insert(0, r'D:\dishlang\data\raw')
from countries import COUNTRIES

print('country count', len(COUNTRIES))
assert len({c[0] for c in COUNTRIES}) == len(COUNTRIES)
assert len({c[1] for c in COUNTRIES}) == len(COUNTRIES)

rows = json.load(open(r'D:\dishlang\data\raw\wiki_rows.json', encoding='utf-8'))

def norm(s):
    s = unicodedata.normalize('NFKD', s)
    s = ''.join(c for c in s if not unicodedata.combining(c))
    s = s.lower()
    s = re.sub(r'^(the|cuisine of|british cuisine)\s*', '', s)
    s = re.sub(r'[^a-z ]', '', s)
    return s.strip()

alias = {
    'cote divoire': 'cote divoire', 'ivory coast': 'cote divoire',
    'czech republic': 'czechia', 'czechia': 'czechia',
    'korea north': 'north korea', 'korea south': 'south korea',
    'gambia': 'gambia', 'the gambia': 'gambia',
    'georgia country': 'georgia',
    'democratic republic of the congo': 'democratic republic of the congo',
    'republic of the congo': 'congo', 'congo': 'congo',
    'united states': 'united states', 'british cuisine': 'united kingdom',
    'united kingdom': 'united kingdom',
    'vatican city': 'vatican city', 'holy see': 'vatican city',
    'timor leste': 'timor leste', 'east timor': 'timor leste',
    'sao tome and principe': 'sao tome and principe',
}

by_norm = {}
for r in rows:
    by_norm[norm(r['country'])] = r

found, missing = [], []
for iso, name, region in COUNTRIES:
    k = norm(name)
    k = alias.get(k, k)
    r = by_norm.get(k)
    if r is None:
        # try alias reverse scan
        for rk, rr in by_norm.items():
            if alias.get(rk, rk) == k:
                r = rr
                break
    if r:
        found.append((iso, name, r['dish_display'][0] if r['dish_display'] else '', r['dish_titles'][:1]))
    else:
        missing.append((iso, name))

print('found', len(found), 'missing', len(missing))
for m in missing:
    print('MISSING', m)
print()
# what rows did not match any country?
used = set()
for iso, name, d, t in found:
    used.add(norm(name))
for rk in by_norm:
    if alias.get(rk, rk) not in {alias.get(u, u) for u in used}:
        print('UNMATCHED ROW:', rk, '->', by_norm[rk]['dish_display'][:2])
