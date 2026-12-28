
# ---------------------------------------------------------------------------
# Ingredient verification corpus
# ---------------------------------------------------------------------------
# Extra spellings that count as evidence for an ingredient when they occur in
# the dish's Wikipedia article.  Only used to *accept* a curated ingredient.
EVIDENCE = {
    "chicken": ["chicken"],
    "beef": ["beef", "cattle"],
    "veal": ["veal"],
    "pork": ["pork"],
    "lamb": ["lamb", "mutton", "sheep"],
    "goat": ["goat"],
    "duck": ["duck"],
    "rabbit": ["rabbit"],
    "frog legs": ["frog"],
    "bacon": ["bacon"],
    "ham": ["ham"],
    "sausage": ["sausage", "chorizo", "kielbasa"],
    "fish": ["fish"],
    "hilsa": ["hilsa", "ilish"],
    "cod": ["cod"],
    "salted cod": ["salt cod", "salted cod", "saltfish", "saltfish", "bacalhau", "clipfish"],
    "dried fish": ["dried fish", "smoked fish", "stockfish"],
    "anchovy": ["anchov", "ikan bilis"],
    "salmon": ["salmon"],
    "tuna": ["tuna", "bonito"],
    "mackerel": ["mackerel"],
    "grouper": ["grouper"],
    "prawn": ["prawn", "shrimp"],
    "crab": ["crab"],
    "lobster": ["lobster", "langoust"],
    "conch": ["conch"],
    "octopus": ["octopus", "ourite"],
    "squid": ["squid", "cuttlefish"],
    "mussels": ["mussel"],
    "clam": ["clam"],
    "snail": ["snail", "escargot"],
    "egg": ["egg"],
    "tofu": ["tofu", "bean curd"],
    "lentils": ["lentil", "dal", "dhal"],
    "split peas": ["split pea", "dhal", "dal"],
    "chickpeas": ["chickpea", "garbanzo", "chana"],
    "black beans": ["black bean", "turtle bean"],
    "kidney beans": ["kidney bean", "red bean"],
    "fava beans": ["fava", "broad bean", "ful"],
    "white beans": ["white bean", "cannellini", "haricot", "navy bean"],
    "mung beans": ["mung"],
    "peanuts": ["peanut", "groundnut", "mancarra"],
    "pumpkin seeds": ["pumpkin seed", "pepita"],
    "almond": ["almond"],
    "hazelnut": ["hazelnut", "filbert"],
    "cashew": ["cashew"],
    "pistachio": ["pistachio"],
    "walnut": ["walnut"],
    "onion": ["onion"],
    "shallot": ["shallot", "scallion", "spring onion"],
    "leek": ["leek"],
    "garlic": ["garlic"],
    "ginger": ["ginger"],
    "lemongrass": ["lemongrass", "lemon grass"],
    "tomato": ["tomato"],
    "potato": ["potato"],
    "sweet potato": ["sweet potato"],
    "cassava": ["cassava", "manioc", "yuca"],
    "yam": ["yam"],
    "taro": ["taro", "dasheen", "eddo"],
    "breadfruit": ["breadfruit"],
    "plantain": ["plantain", "matooke", "green banana", "green fig"],
    "carrot": ["carrot"],
    "cabbage": ["cabbage"],
    "napa cabbage": ["napa cabbage", "chinese cabbage", "baechu"],
    "sauerkraut": ["sauerkraut"],
    "kale": ["kale", "boerenkool"],
    "spinach": ["spinach", "chard"],
    "lettuce": ["lettuce"],
    "leafy greens": ["greens", "leafy", "callaloo", "bitterleaf", "spinach", "amaranth"],
    "cassava leaves": ["cassava leaf", "cassava leaves", "pondu", "saka-saka", "matapa"],
    "taro leaves": ["taro leaf", "taro leaves", "luau", "palusami"],
    "collard greens": ["collard"],
    "okra": ["okra"],
    "eggplant": ["eggplant", "aubergine", "brinjal"],
    "bell pepper": ["bell pepper", "capsicum", "sweet pepper"],
    "chili pepper": ["chilli", "chili", "chile", "pepper"],
    "cucumber": ["cucumber"],
    "pumpkin": ["pumpkin"],
    "squash": ["squash"],
    "cauliflower": ["cauliflower"],
    "mushroom": ["mushroom"],
    "seaweed": ["seaweed", "nori", "kelp", "wakame"],
    "bamboo shoots": ["bamboo"],
    "bean sprouts": ["bean sprout", "sprout"],
    "green peas": ["green pea", "peas"],
    "green beans": ["green bean"],
    "radish": ["radish", "daikon", "mooli"],
    "beetroot": ["beetroot", "beet"],
    "turnip": ["turnip", "swede", "rutabaga"],
    "olive": ["olive"],
    "grape leaves": ["grape leaf", "vine leaf", "vine leaves"],
    "banana leaves": ["banana leaf", "banana leaves"],
    "avocado": ["avocado"],
    "rice": ["rice"],
    "basmati rice": ["basmati"],
    "glutinous rice": ["glutinous rice", "sticky rice"],
    "wheat flour": ["flour", "wheat"],
    "semolina": ["semolina"],
    "couscous grain": ["couscous"],
    "bulgur": ["bulgur", "burghul"],
    "cracked wheat": ["cracked wheat", "wheat"],
    "maize flour": ["maize", "cornmeal", "mealie", "corn flour"],
    "cornmeal": ["cornmeal", "maize", "polenta"],
    "corn": ["corn", "maize", "sweetcorn"],
    "millet": ["millet"],
    "sorghum": ["sorghum", "dura"],
    "teff": ["teff", "injera"],
    "buckwheat": ["buckwheat"],
    "barley": ["barley"],
    "oats": ["oat"],
    "rye flour": ["rye"],
    "noodles": ["noodle", "pasta"],
    "rice noodles": ["rice noodle", "vermicelli"],
    "pasta": ["pasta", "spaghetti", "fettuccine", "macaroni"],
    "bread": ["bread", "toast", "loaf"],
    "pita bread": ["pita", "pitta"],
    "maize tortilla": ["tortilla", "masa"],
    "filo pastry": ["filo", "phyllo", "yufka"],
    "quinoa": ["quinoa"],
    "sago starch": ["sago"],
    "milk": ["milk"],
    "butter": ["butter"],
    "cream": ["cream"],
    "yogurt": ["yogurt", "yoghurt", "qurut", "curd"],
    "cheese": ["cheese", "sirene", "kashkaval", "ricotta"],
    "feta cheese": ["feta"],
    "mozzarella": ["mozzarella"],
    "parmesan": ["parmesan", "parmigiano", "pecorino"],
    "ghee": ["ghee", "clarified butter"],
    "sour cream": ["sour cream", "smantana"],
    "cheese curds": ["cheese curd", "curds"],
    "buttermilk": ["buttermilk", "kefir"],
    "vegetable oil": ["oil"],
    "olive oil": ["olive oil"],
    "coconut oil": ["coconut oil"],
    "palm oil": ["palm oil", "palm butter", "palm nut"],
    "lard": ["lard", "tallow", "suet"],
    "sesame oil": ["sesame oil"],
    "mustard oil": ["mustard oil"],
    "mayonnaise": ["mayonnaise", "mayo"],
    "lemon": ["lemon"],
    "lime": ["lime"],
    "vinegar": ["vinegar"],
    "tamarind": ["tamarind"],
    "preserved lemon": ["preserved lemon"],
    "salt": ["salt"],
    "black pepper": ["black pepper", "peppercorn"],
    "cumin": ["cumin", "jeera"],
    "coriander seed": ["coriander", "dhania"],
    "turmeric": ["turmeric", "haldi"],
    "paprika": ["paprika"],
    "chili powder": ["chilli powder", "chili powder", "chile powder", "cayenne", "gochugaru"],
    "cinnamon": ["cinnamon", "cassia"],
    "cloves": ["clove"],
    "cardamom": ["cardamom", "elaichi"],
    "nutmeg": ["nutmeg", "mace"],
    "saffron": ["saffron"],
    "bay leaf": ["bay leaf", "bay leaves", "laurel"],
    "oregano": ["oregano"],
    "thyme": ["thyme"],
    "rosemary": ["rosemary"],
    "parsley": ["parsley"],
    "cilantro": ["coriander", "cilantro"],
    "mint": ["mint"],
    "basil": ["basil"],
    "dill": ["dill"],
    "vanilla": ["vanilla"],
    "star anise": ["star anise", "anise"],
    "caraway seed": ["caraway"],
    "fenugreek": ["fenugreek", "hilbeh", "methi"],
    "curry powder": ["curry powder", "curry"],
    "garam masala": ["garam masala"],
    "berbere": ["berbere"],
    "harissa": ["harissa"],
    "soy sauce": ["soy sauce", "soya sauce", "shoyu"],
    "miso": ["miso"],
    "shrimp paste": ["shrimp paste", "belacan", "terasi", "kapi"],
    "fish sauce": ["fish sauce", "nam pla", "nuoc mam"],
    "tomato paste": ["tomato paste", "tomato puree", "concentrate"],
    "mustard": ["mustard"],
    "sesame seeds": ["sesame"],
    "sugar": ["sugar", "jaggery", "palm sugar"],
    "honey": ["honey"],
    "chocolate": ["chocolate", "cocoa"],
    "cocoa": ["cocoa", "chocolate"],
    "water": ["water"],
    "stock": ["stock", "broth", "bouillon", "gravy"],
    "coconut milk": ["coconut milk", "coconut cream", "santan"],
    "wine": ["wine", "vinho", "vino"],
    "beer": ["beer", "ale", "lager"],
    "apple": ["apple"],
    "banana": ["banana"],
    "coconut": ["coconut"],
    "date": ["date"],
    "fig": ["fig"],
    "grape": ["grape"],
    "jackfruit": ["jackfruit"],
    "kiwifruit": ["kiwi"],
    "mango": ["mango"],
    "orange": ["orange"],
    "papaya": ["papaya"],
    "pineapple": ["pineapple"],
    "pomegranate": ["pomegranate"],
    "raisin": ["raisin", "sultana", "currant"],
    "tamarind fruit": ["tamarind"],
    "ackee": ["ackee"],
}

TAG_WEIGHTS = {
    "salt": 0.30,
    "umami": 0.22,
    "acidic": 0.32,
    "sweet": 0.22,
    "fat": 0.24,
    "bitter": 0.25,
}


def _norm(text):
    """Lowercase and strip wiki markup so substring checks behave."""
    text = re.sub(r"<ref[^>]*/>", " ", text)
    text = re.sub(r"<ref.*?</ref>", " ", text, flags=re.S)
    text = re.sub(r"\{\{[^{}]*\}\}", " ", text)
    text = re.sub(r"\[\[(?:[^\]|]*\|)?([^\]]*)\]\]", r" \1 ", text)
    text = re.sub(r"[^a-z0-9 ]+", " ", text.lower())
    return re.sub(r"\s+", " ", text)


def load_corpus():
    if not os.path.exists(CACHE_PATH):
        return {}
    with open(CACHE_PATH, encoding="utf-8") as fh:
        raw = json.load(fh)
    return {title: _norm(text) for title, text in raw.items() if text}


def verify(ingredient, haystack):
    """True if the dish's article supports this ingredient."""
    if not haystack:
        return False
    for needle in EVIDENCE.get(ingredient, [ingredient]):
        needle = needle.lower()
        if re.search(r"\b" + re.escape(needle) + r"\b", haystack):
            return True
    return False


def derive_taste(ingredient_names):
    """Taste vector from ingredient classes/tags only (0.0-1.0)."""
    counts = {tag: 0 for tag in TAG_WEIGHTS}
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

    def cap(x):
        return round(min(1.0, x), 2)

    return {
        "salt": cap(TAG_WEIGHTS["salt"] * counts["salt"] + 0.10 * counts["umami"]),
        "sour": cap(TAG_WEIGHTS["acidic"] * counts["acidic"]),
        "sweet": cap(TAG_WEIGHTS["sweet"] * counts["sweet"] + 0.08 * fruits),
        "umami": cap(TAG_WEIGHTS["umami"] * counts["umami"] + 0.10 * counts["salt"]),
        "fat": cap(TAG_WEIGHTS["fat"] * counts["fat"]),
        "bitter": cap(TAG_WEIGHTS["bitter"] * counts["bitter"]),
        "heat": cap(0.45 * pungent_seasoning + 0.08 * pungent_vegetable),
    }


def build():
    corpus = load_corpus()
    if not corpus:
        print("WARNING: no verification corpus at %s - ingredient lists will be dropped"
              % CACHE_PATH)

    # ---- validate the curated data before touching the database -----------
    problems = []
    iso_codes = {c[0] for c in COUNTRIES}
    seen_iso = set()
    for row in DISHES:
        iso, name, cat, desc, src, conf, title, ings = row
        if iso not in iso_codes:
            problems.append("unknown iso2 %r" % iso)
        if iso in seen_iso:
            problems.append("duplicate dish for %s" % iso)
        seen_iso.add(iso)
        if conf not in ("high", "medium", "low"):
            problems.append("bad confidence %r" % conf)
        if not src.startswith("http"):
            problems.append("bad source for %s: %r" % (iso, src))
        for ing in ings:
            if ing not in INGREDIENTS:
                problems.append("unknown ingredient %r in %s" % (ing, iso))
    if problems:
        for p in problems:
            print("DATA PROBLEM:", p)
        raise SystemExit(1)

    missing_dish = iso_codes - seen_iso
    if missing_dish:
        print("WARNING: countries without a dish: %s" % sorted(missing_dish))

    # ---- rebuild ----------------------------------------------------------
    for path in (DB_PATH, CSV_PATH):
        if os.path.exists(path):
            os.remove(path)
    con = sqlite3.connect(DB_PATH)
    con.execute("PRAGMA foreign_keys = ON")
    con.executescript(SCHEMA)
    con.executemany("INSERT INTO countries VALUES (?,?,?)", COUNTRIES)

    used_ingredients = set()
    dropped = []
    dish_rows = []
    pair_rows = []
    taste_rows = []

    for dish_id, row in enumerate(DISHES, start=1):
        iso, name, cat, desc, src, conf, title, ings = row
        haystack = corpus.get(title, "")

        kept = [i for i in ings if verify(i, haystack)]
        rejected = [i for i in ings if i not in kept]
        if rejected:
            dropped.append((iso, name, title, rejected))
        if len(kept) < 2:
            if kept:
                dropped.append((iso, name, title, ["(list dropped: fewer than 2 verified)"]))
            kept = []
            if conf == "high":
                conf = "medium"
            elif conf == "medium":
                conf = "low"
        dish_rows.append((dish_id, iso, name, cat, desc, src, conf))
        for ing in kept:
            used_ingredients.add(ing)
            pair_rows.append((dish_id, ing))
        if kept:
            taste_rows.append((dish_id, derive_taste(kept)))

    con.executemany("INSERT INTO dishes VALUES (?,?,?,?,?,?,?)", dish_rows)

    ordered = sorted(used_ingredients)
    ing_ids = {}
    for ing_id, name in enumerate(ordered, start=1):
        ing_ids[name] = ing_id
        cls, tags = INGREDIENTS[name]
        con.execute("INSERT INTO ingredients VALUES (?,?,?,?)", (ing_id, name, cls, tags))

    con.executemany(
        "INSERT INTO dish_ingredients VALUES (?,?)",
        [(d, ing_ids[i]) for d, i in pair_rows],
    )
    con.executemany(
        "INSERT INTO taste_profiles VALUES (?,?,?,?,?,?,?,?)",
        [(d, t["salt"], t["sour"], t["sweet"], t["umami"], t["fat"], t["bitter"], t["heat"])
         for d, t in taste_rows],
    )
    con.commit()
    con.close()

    export_csv()
    report(dropped)


def export_csv():
    con = sqlite3.connect(DB_PATH)
    con.row_factory = sqlite3.Row
    rows = con.execute("""
        SELECT c.iso2, c.name AS country, c.region,
               d.name AS dish, d.category, d.confidence, d.source_url,
               i.name AS ingredient, i.class AS ingredient_class, i.tags AS ingredient_tags,
               t.salt, t.sour, t.sweet, t.umami, t.fat, t.bitter, t.heat
        FROM countries c
        JOIN dishes d ON d.country_iso2 = c.iso2
        LEFT JOIN dish_ingredients di ON di.dish_id = d.id
        LEFT JOIN ingredients i ON i.id = di.ingredient_id
        LEFT JOIN taste_profiles t ON t.dish_id = d.id
        ORDER BY c.name, d.name, i.name
    """).fetchall()
    cols = ["iso2", "country", "region", "dish", "category", "confidence", "source_url",
            "ingredient", "ingredient_class", "ingredient_tags",
            "salt", "sour", "sweet", "umami", "fat", "bitter", "heat"]
    with open(CSV_PATH, "w", encoding="utf-8", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(cols)
        for r in rows:
            w.writerow([r[c] for c in cols])
    con.close()


def report(dropped):
    con = sqlite3.connect(DB_PATH)
    q = lambda s: con.execute(s).fetchone()[0]
    n_countries = q("SELECT COUNT(*) FROM countries")
    n_dishes = q("SELECT COUNT(*) FROM dishes")
    n_ing = q("SELECT COUNT(*) FROM ingredients")
    n_pairs = q("SELECT COUNT(*) FROM dish_ingredients")
    n_taste = q("SELECT COUNT(*) FROM taste_profiles")
    with_dish = q("SELECT COUNT(DISTINCT country_iso2) FROM dishes")
    with_ings = q("SELECT COUNT(DISTINCT dish_id) FROM dish_ingredients")
    no_dish = con.execute(
        "SELECT iso2, name FROM countries WHERE iso2 NOT IN (SELECT country_iso2 FROM dishes)"
    ).fetchall()
    print()
    print("countries           %4d" % n_countries)
    print("dishes              %4d  (%d countries covered)" % (n_dishes, with_dish))
    print("ingredients         %4d" % n_ing)
    print("dish_ingredients    %4d  (%d dishes have ingredients)" % (n_pairs, with_ings))
    print("taste_profiles      %4d" % n_taste)
    print("confidence          " + ", ".join(
        "%s=%d" % (c, q("SELECT COUNT(*) FROM dishes WHERE confidence='%s'" % c))
        for c in ("high", "medium", "low")))
    if no_dish:
        print("countries with no dish:", no_dish)
    if dropped:
        print()
        print("ingredients not supported by the cited article (dropped):")
        for iso, name, title, bad in dropped:
            print("  %s %-34s [%s] %s" % (iso, name, title, ", ".join(bad)))
    con.close()


if __name__ == "__main__":
    build()
