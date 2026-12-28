import sys
sys.path.insert(0, r'D:\dishlang\data')
import importlib, build
importlib.reload(build)
titles = sorted({row[6] for row in build.DISHES})
with open(r'D:\dishlang\data\raw\titles_dishes.txt', 'w', encoding='utf-8') as fh:
    fh.write("\n".join(titles))
print(len(titles), "titles written")
