p = r'D:\dishlang\data\build.py'
s = open(p, encoding='utf-8').read()

# salt is what "seasoned"/"salted" means in a recipe article
s = s.replace('    "salt": ["salt"],', '    "salt": ["salt", "seasoned", "seasoning", "salted"],')

# canonical-name consolidation: same ingredient, different wording
merge_block = '''
# Synonyms folded onto one canonical ingredient name so the table is deduplicated
# (e.g. ugali's "maize flour" and mamaliga's "cornmeal" are the same thing).
MERGE = {
    "maize flour": "cornmeal",
    "white beans": "beans",
    "kidney beans": "beans",
    "pita bread": "bread",
}


def canonical(names):
    """Map to canonical names and drop duplicates, keeping order."""
    out = []
    for name in names:
        name = MERGE.get(name, name)
        if name not in out:
            out.append(name)
    return out

'''
s = s.replace("\nTAG_WEIGHTS = {", merge_block + "\nTAG_WEIGHTS = {")

# apply canonicalisation to the verified list
s = s.replace("""        kept = [i for i in ings if verify(i, haystack)]
        rejected = [i for i in ings if i not in kept]""",
"""        verified = [i for i in ings if verify(i, haystack)]
        kept = canonical(verified)
        rejected = [i for i in ings if i not in verified]""")

open(p, 'w', encoding='utf-8' if False else 'utf-8').write(s)
print("patched")
