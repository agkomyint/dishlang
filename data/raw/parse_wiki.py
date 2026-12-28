import re, json

t = open(r'D:\dishlang\data\raw\national_dish.wiki', encoding='utf-8').read()
sec = t[t.find('==By country=='):t.find('==Latin American dishes==')]
lines = [l for l in sec.split('\n') if l.startswith('*') and not l.startswith('**')]

def strip_refs(s):
    s = re.sub(r'<ref[^>]*/>', '', s)
    return re.sub(r'<ref.*?</ref>', '', s, flags=re.S)

rows = []
for l in lines:
    l = strip_refs(l)
    m = re.match(r'\*\s*\[\[([^\]|]+)(?:\|([^\]]+))?\]\]\s*:?\s*(.*)', l, re.S)
    if not m:
        print('SKIP', repr(l[:100]))
        continue
    country = (m.group(2) or m.group(1)).strip()
    rest = m.group(3).strip()
    links = re.findall(r'\[\[([^\]|#]+)(?:\|([^\]]+))?\]\]', rest)
    rows.append({
        'country': country,
        'link_target': m.group(1).strip(),
        'dish_titles': [a.strip() for a, b in links],
        'dish_display': [b.strip() if b else a.strip() for a, b in links],
    })

out = open(r'D:\dishlang\data\raw\rows.tsv', 'w', encoding='utf-8')
for r in rows:
    out.write('%s\t%s\t%s\n' % (r['country'], r['dish_display'][0] if r['dish_display'] else '',
                                r['dish_titles'][0] if r['dish_titles'] else ''))
out.close()
json.dump(rows, open(r'D:\dishlang\data\raw\wiki_rows.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print('parsed', len(rows))
