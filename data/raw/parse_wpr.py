import re, html, json

h = open(r'D:\dishlang\data\raw\wpr.html', encoding='utf-8', errors='replace').read()
# strip scripts/styles
h = re.sub(r'<script.*?</script>', ' ', h, flags=re.S)
h = re.sub(r'<style.*?</style>', ' ', h, flags=re.S)
rows = re.findall(r'<tr[^>]*>(.*?)</tr>', h, flags=re.S)
print('tr count', len(rows))
out = []
for r in rows:
    cells = re.findall(r'<t[dh][^>]*>(.*?)</t[dh]>', r, flags=re.S)
    cells = [html.unescape(re.sub(r'<[^>]+>', '', c)).strip() for c in cells]
    if len(cells) >= 2:
        out.append(cells)
print('rows', len(out))
for o in out[:5]:
    print(o)
json.dump(out, open(r'D:\dishlang\data\raw\wpr_rows.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
want = ['Sudan', 'Malawi', 'Mozambique', 'Seychelles', 'South Sudan', 'Sao Tome', 'Namibia',
        'Mauritania', 'Sierra Leone', 'Turkmenistan', 'Timor', 'Kitts', 'Kitts', 'Lucia',
        'Vincent', 'Papua', 'Solomon', 'Micronesia', 'Palau', 'Samoa', 'Vietnam']
for o in out:
    if any(w.lower() in o[0].lower() for w in want):
        print('>>', o)
