import sqlite3
con = sqlite3.connect(r'D:\dishlang\data\cuisines.db')
rows = con.execute("""
 SELECT d.id, c.iso2, d.name, d.confidence, COUNT(di.ingredient_id) n
 FROM dishes d JOIN countries c ON c.iso2=d.country_iso2
 LEFT JOIN dish_ingredients di ON di.dish_id=d.id
 GROUP BY d.id ORDER BY n, c.iso2""").fetchall()
print("dishes by ingredient count:")
for r in rows:
    if r[4] < 4:
        ings = [x[0] for x in con.execute(
            "SELECT i.name FROM dish_ingredients di JOIN ingredients i ON i.id=di.ingredient_id WHERE di.dish_id=?", (r[0],))]
        print("%s %-32s n=%d %s | %s" % (r[1], r[2], r[4], r[3], ", ".join(ings)))
print("total", len(rows), "with>=4", sum(1 for r in rows if r[4] >= 4))
