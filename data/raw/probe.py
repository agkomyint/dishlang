import json, re, sys

cache = json.load(open(r'D:\dishlang\data\raw\articles.json', encoding='utf-8'))
titles = [l.strip() for l in open(sys.argv[1], encoding='utf-8') if l.strip()]

def clean(s):
    s = re.sub(r'<ref[^>]*/>', '', s)
    s = re.sub(r'<ref.*?</ref>', '', s, flags=re.S)
    s = re.sub(r'\{\{[^{}]*\}\}', '', s)
    return s

for t in dict.fromkeys(titles):
    text = cache.get(t)
    if not text:
        print('==', t, 'NO TEXT')
        continue
    c = clean(text)
    hits = [m.start() for m in re.finditer(r'national dish', c, re.I)]
    print('==', t, 'len', len(c), 'hits', len(hits))
    for h in hits[:4]:
        print('   ...', re.sub(r'\s+', ' ', c[max(0, h - 220):h + 160]))
