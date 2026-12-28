import re

p = r'D:\dishlang\data\build.py'
s = open(p, encoding='utf-8').read()

# ---- 1. extend the ingredient vocabulary ---------------------------------
vocab_add = '''    "carp": ("Protein", "umami"),
    "cassareep": ("Seasoning", "sweet,umami"),
    "beans": ("Protein", "umami"),
'''
s = s.replace('    "chicken": ("Protein", "umami"),\n', vocab_add + '    "chicken": ("Protein", "umami"),\n', 1)

s = s.replace('    "tamarind": ("Acid", "acidic,sweet"),\n',
              '    "tamarind": ("Acid", "acidic,sweet"),\n    "citrus juice": ("Acid", "acidic"),\n', 1)

s = s.replace('    "tomato": ("Vegetable", "acidic,umami"),\n',
              '    "tomato": ("Vegetable", "acidic,umami"),\n    "tomatillo": ("Vegetable", "acidic"),\n', 1)

# ---- 2. extend the evidence lists ---------------------------------------
s = s.replace('    "pork": ["pork"],', '    "pork": ["pork", "ham", "prosciutto", "prsut"],')
s = s.replace('    "pumpkin seeds": ["pumpkin seed", "pepita"],',
              '    "pumpkin seeds": ["pumpkin seed", "pepita", "gourd seed"],')
s = s.replace('    "chicken": ["chicken"],',
              '''    "chicken": ["chicken"],
    "carp": ["carp", "barb"],
    "cassareep": ["cassareep", "cassarep"],
    "beans": ["bean"],
    "citrus juice": ["citrus"],
    "tomatillo": ["tomatillo"],''')

# ---- 3. per-dish corrections --------------------------------------------
new_lists = {
    "GY": '["beef", "cassareep"]',  # placeholder, replaced below
}
new_lists = {
    "GY": ["beef", "cassareep", "chili pepper", "cinnamon", "cloves", "sugar", "salt"],
    "HT": ["pork", "citrus juice", "garlic", "onion", "chili pepper", "salt", "vegetable oil"],
    "IQ": ["carp", "tamarind", "tomato", "onion", "olive oil", "salt"],
    "ME": ["pork", "salt", "black pepper"],
    "RW": ["cassava leaves", "peanuts", "tomato", "onion", "cilantro", "garlic"],
    "CV": ["corn", "beans", "pork", "sausage", "beef", "goat", "chicken", "fish"],
    "GQ": ["corn", "beans", "tomato", "onion", "vegetable oil", "salt"],
    "MC": ["wheat flour", "spinach", "rice", "cheese", "egg", "olive oil", "salt"],
    "AD": ["beef", "chicken", "garlic", "parsley", "pasta", "cabbage", "salt"],
    "SV": ["maize flour", "cheese", "beans", "pork", "salt", "vegetable oil"],
    "GT": ["chicken", "beef", "pumpkin seeds", "tomatillo", "tomato", "chili pepper", "salt"],
    "ML": ["tomato", "vinegar", "wheat flour", "rice", "lemon", "beef"],
    "FI": ["rye flour", "water", "salt"],
}
# fix typos introduced above
new_lists["HT"] = ["pork", "citrus juice", "garlic", "onion", "chili pepper", "salt", "vegetable oil"]
new_lists["MC"] = ["wheat flour", "spinach", "rice", "cheese", "egg", "olive oil", "salt"]
new_lists["AD"] = ["beef", "chicken", "garlic", "parsley", "pasta", "cabbage", "salt"]

lines = s.split("\n")
out = []
current_iso = None
for i, line in enumerate(lines):
    m = re.match(r'    \("([A-Z]{2})", ', line)
    if m:
        current_iso = m.group(1)
    if current_iso in new_lists and line.startswith("     ["):
        line = "     " + repr(new_lists[current_iso]).replace("'", '"')
        current_iso = None
    out.append(line)
s = "\n".join(out)

# ---- 4. better source articles ------------------------------------------
s = s.replace('("FI", "Ruisleipä", "bread",\n     "Finnish sour rye bread, the everyday national bread.",\n     NATIONAL_DISH_URL, "medium", "Ruisleipä",',
              '("FI", "Ruisleipä", "bread",\n     "Finnish sour rye bread, the everyday national bread.",\n     NATIONAL_DISH_URL, "medium", "Rye bread",')
s = s.replace('"medium", "Shuwa",', '"medium", "Omani cuisine",')

open(p, 'w', encoding='utf-8').write(s)
print("patched")
