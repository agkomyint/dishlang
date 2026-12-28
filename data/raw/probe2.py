import json, re, sys

cache = json.load(open(r'D:\dishlang\data\raw\articles.json', encoding='utf-8'))

def clean(s):
    s = re.sub(r'<ref[^>]*/>', '', s)
    s = re.sub(r'<ref.*?</ref>', '', s, flags=re.S)
    s = re.sub(r'\{\{[^{}]*\}\}', '', s)
    s = re.sub(r'\[\[File:[^\]]*\]\]', '', s, flags=re.S)
    s = re.sub(r'\[\[(?:[^\]|]*\|)?([^\]]*)\]\]', r'\1', s)
    s = re.sub(r"'''?", '', s)
    return s

for t in sys.argv[1:]:
    text = cache.get(t)
    print('=' * 20, t)
    if not text:
        print('NO TEXT')
        continue
    c = clean(text)
    # keep only lines that look like dish lists
    lines = [l.strip() for l in c.split('\n')]
    keep = [l for l in lines if l.startswith('*') or l.startswith('==')]
    print(re.sub(r'\s+', ' ', ' | '.join(keep))[:2200])
