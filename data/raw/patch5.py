p = r'D:\dishlang\data\build.py'
s = open(p, encoding='utf-8').read()

pairs = [
    ('"cheese": ("Dairy", "salt,umami,milk_protein")',
     '"cheese": ("Dairy", "salt,umami,fat,milk_protein")'),
    ('"feta cheese": ("Dairy", "salt,umami,milk_protein")',
     '"feta cheese": ("Dairy", "salt,umami,fat,milk_protein")'),
    ('"mozzarella": ("Dairy", "umami,milk_protein")',
     '"mozzarella": ("Dairy", "umami,fat,milk_protein")'),
    ('"parmesan": ("Dairy", "salt,umami,milk_protein")',
     '"parmesan": ("Dairy", "salt,umami,fat,milk_protein")'),
    ('"cheese curds": ("Dairy", "umami,milk_protein")',
     '"cheese curds": ("Dairy", "umami,fat,milk_protein")'),
    ('    "fat": 0.24,', '    "fat": 0.28,'),
]
for a, b in pairs:
    assert a in s, a
    s = s.replace(a, b)

# ---- heat: per-ingredient intensity instead of a pungent-count proxy -----
heat_block = '''
# Heat (capsaicin-like pungency) is a property of the ingredient, not of the
# dish, so it is curated once here and combined with 1-prod(1-h).  Everything
# absent from this table contributes nothing; mild aromatics that merely carry
# the "pungent" tag (cumin, turmeric, cinnamon...) are near zero.
HEAT = {
    "chili pepper": 0.85,
    "chili powder": 0.80,
    "berbere": 0.75,
    "harissa": 0.70,
    "curry powder": 0.30,
    "paprika": 0.20,
    "garam masala": 0.15,
    "black pepper": 0.15,
    "mustard": 0.15,
    "ginger": 0.12,
    "cloves": 0.05,
    "fenugreek": 0.05,
    "garlic": 0.04,
    "cumin": 0.03,
    "radish": 0.03,
    "onion": 0.02,
    "shallot": 0.02,
    "coriander seed": 0.02,
    "turmeric": 0.02,
    "cinnamon": 0.02,
    "cardamom": 0.02,
    "star anise": 0.02,
    "caraway seed": 0.02,
    "lemongrass": 0.02,
    "shrimp paste": 0.02,
    "nutmeg": 0.01,
}

'''
s = s.replace("\ndef derive_taste(", heat_block + "\ndef derive_taste(")

old_fn = '''    counts = {tag: 0 for tag in TAG_WEIGHTS}
    pungent_seasoning = pungent_vegetable = fruits = 0
    for name in ingredient_names:
        cls, tags = INGREDIENTS[name]
        tagset = [t for t in tags.split(",") if t]
        for tag in tagset:
            if tag in counts:
                counts[tag] += 1
        if "pungent" in tagset:
            if cls == "Seasoning":
                pungent_seasoning += 1
            else:
                pungent_vegetable += 1
        if cls == "Fruit":
            fruits += 1
'''
new_fn = '''    counts = {tag: 0 for tag in TAG_WEIGHTS}
    fruits = 0
    heat = 0.0
    for name in ingredient_names:
        cls, tags = INGREDIENTS[name]
        tagset = [t for t in tags.split(",") if t]
        for tag in tagset:
            if tag in counts:
                counts[tag] += 1
        if cls == "Fruit":
            fruits += 1
        heat = 1.0 - (1.0 - heat) * (1.0 - HEAT.get(name, 0.0))
'''
assert old_fn in s
s = s.replace(old_fn, new_fn)

s = s.replace('''        "heat": cap(0.45 * pungent_seasoning + 0.08 * pungent_vegetable),''',
              '''        "heat": cap(heat),''')
s = s.replace('''        "heat": cap(0.45 * pungent_seasoning + 0.08 * pungent_vegetable),''',
              '''        "heat": cap(heat),''')
s = s.replace('''        "heat": cap(0.45 * pungent_seasoning + 0.08 * pungent_vegetable),''',
              '''        "heat": cap(heat),''')

open(p, 'w', encoding='utf-8').write(s)
print("patched")
