import sqlite3
con = sqlite3.connect(r'D:\dishlang\data\cuisines.db')
con.row_factory = sqlite3.Row
print("--- sample taste profiles")
for name in ["Pad thai", "Ema datshi", "Soda bread", "Kimchi", "Pavlova", "Couscous", "Couscous",
             "Ceviche", "Ceviche", "Fondue", "Doro wat", "Sushi", "Borscht", "Borscht"]:
    r = con.execute("""SELECT d.name, t.* FROM dishes d JOIN taste_profiles t ON t.dish_id=d.id
                       WHERE d.name=?""", (name,)).fetchone()
    if r:
        print("%-14s salt=%.2f sour=%.2f sweet=%.2f umami=%.2f fat=%.2f bitter=%.2f heat=%.2f"
              % (r["name"], r["salt"], r["sour"], r["sweet"], r["umami"], r["fat"], r["bitter"], r["heat"]))
print()
print("--- ranges")
for col in ["salt", "sour", "sweet", "umami", "fat", "bitter", "heat"]:
    r = con.execute("SELECT MIN(%s), MAX(%s), AVG(%s) FROM taste_profiles" % (col, col, col)).fetchone()
    print("%-7s min=%.2f max=%.2f avg=%.2f" % (col, r[0], r[1], r[2]))
print()
print("--- top heat")
for r in con.execute("""SELECT d.name, c.name, t.heat FROM taste_profiles t
        JOIN dishes d ON d.id=t.dish_id JOIN countries c ON c.iso2=d.country_iso2
        ORDER BY t.heat DESC LIMIT 6"""):
    print("  ", r[0], r[1], r[2])
print("--- all-zero profiles:", con.execute(
    "SELECT COUNT(*) FROM taste_profiles WHERE salt=0 AND sour=0 AND sweet=0 AND umami=0 AND fat=0 AND bitter=0 AND heat=0").fetchone()[0])
print("--- ingredient classes")
for r in con.execute("SELECT class, COUNT(*) FROM ingredients GROUP BY class ORDER BY 2 DESC"):
    print("  ", r[0], r[1])
print("--- tag vocabulary check")
allowed = {"salt", "umami", "acidic", "sweet", "fat", "pungent", "bitter",
           "allergen:sesame", "allergen:peanut", "allergen:tree_nut", "milk_protein", "gluten"}
bad = []
for r in con.execute("SELECT name, tags FROM ingredients"):
    for t in (r[1] or "").split(","):
        if t and t not in allowed:
            bad.append((r[0], t))
print("  bad tags:", bad)
print("--- ingredient class vocabulary check")
cls = {r[0] for r in con.execute("SELECT DISTINCT class FROM ingredients")}
print("  classes:", sorted(cls))
