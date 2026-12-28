import re

p = r'D:\dishlang\data\build.py'
s = open(p, encoding='utf-8').read()

# (old field-7 title, new field-7 title)
title_fixes = [
    ('"medium", "Shisa nyama",', '"medium", "Braai",'),
    ('"medium", "Kapana (food)",', '"medium", "Namibian cuisine",'),
    ('"high", "Caldo de mancarra",', '"high", "Bissau-Guinean cuisine",'),
    ('"high", "Vepro knedlo zelo",', '"high", "Vepřo knedlo zelo",'),
    ('"medium", "Njeguski prsut",', '"medium", "Njeguški pršut",'),
    ('"low", "Fettuccine alla papalina",', '"low", "List of Italian foods and drinks",'),
    ('"high", "Pepian",', '"high", "Pepián",'),
    ('"medium", "Panipopo",', '"medium", "Samoan cuisine",'),
]
for old, new in title_fixes:
    assert s.count(old) >= 1, (old, s.count(old))
    s = s.replace(old, new)

# restore canonical diacritics in display names
name_fixes = [
    ('"Ruisleipa"', '"Ruisleipä"'),
    ('"Farikal"', '"Fårikål"'),
    ('"Kasknopfle"', '"Käsknöpfle"'),
    ('"Vepro knedlo zelo"', '"Vepřo knedlo zelo"'),
    ('"Mamaliga"', '"Mămăligă"'),
    ('"Tave kosi"', '"Tavë kosi"'),
    ('"Cevapi"', '"Ćevapi"'),
    ('"Zagorski strukli"', '"Zagorski štrukli"'),
    ('"Njeguski prsut"', '"Njeguški pršut"'),
    ('"Pepian"', '"Pepián"'),
    ('"Ndole"', '"Ndolé"'),
    ('"Attieke"', '"Attiéké"'),
    ('"Saltenas"', '"Salteñas"'),
    ('"Pabellon criollo"', '"Pabellón criollo"'),
    ('"Stegt flaesk"', '"Stegt flæsk"'),
    ('"Kottbullar"', '"Köttbullar"'),
    ('"Bariis iskukaris"', '"Bariis iskukaris"'),
]
for old, new in name_fixes:
    if old == new:
        continue
    assert s.count(old) >= 1, (old, s.count(old))
    s = s.replace(old, new)

open(p, 'w', encoding='utf-8').write(s)
print('patched')
