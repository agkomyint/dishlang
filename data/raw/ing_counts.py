import sqlite3
con = sqlite3.connect(r'D:\dishlang\data\cuisines.db')
rows = con.execute("""SELECT i.name, i.class, COUNT(*) n FROM ingredients i
 JOIN dish_ingredients di ON di.ingredient_id=i.id GROUP BY i.id ORDER BY n, i.name""").fetchall()
print("total", len(rows))
print("used once:", sum(1 for r in rows if r[2] == 1))
for r in rows:
    print("%-22s %-10s %d" % r)
