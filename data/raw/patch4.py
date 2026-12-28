p = r'D:\dishlang\data\build.py'
s = open(p, encoding='utf-8').read()
old = '''MERGE = {
    "maize flour": "cornmeal",
    "white beans": "beans",
    "white beans": "beans",
    "kidney beans": "beans",
    "pita bread": "bread",
}'''
new = '''MERGE = {
    "maize flour": "cornmeal",
    "white beans": "beans",
    "kidney beans": "beans",
    "mung beans": "beans",
    "pita bread": "bread",
    "napa cabbage": "cabbage",
    "cracked wheat": "bulgur",
    "couscous grain": "semolina",
}'''
assert old in s
s = s.replace(old, new)
open(p, 'w', encoding='utf-8').write(s)
print("ok")
