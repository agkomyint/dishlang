import sqlite3
con = sqlite3.connect(r'D:\dishlang\data\cuisines.db')
q = """SELECT d.id, d.name, c.name FROM taste_profiles t JOIN dishes d ON d.id=t.dish_id
       JOIN countries c ON c.iso2=d.country_iso2
       WHERE salt=0 AND sour=0 AND sweet=0 AND umami=0 AND fat=0 AND bitter=0 AND heat=0"""
for did, dn, cn in con.execute(q):
    ings = [x[0] for x in con.execute(
        "SELECT i.name FROM dish_ingredients di JOIN ingredients i ON i.id=di.ingredient_id WHERE di.dish_id=?",
        (did,))]
    print(did, dn, cn, ings)
