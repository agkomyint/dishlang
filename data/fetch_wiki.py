"""Populate data/raw/articles.json with wikitext from en.wikipedia.org.

Uses the index.php?action=raw endpoint (gentle on rate limits), resolves
redirects, and caches by requested title.  Usage:

    python fetch_wiki.py titles.txt

The resulting cache is the verification corpus used by build.py: an ingredient
is only kept for a dish if its name occurs in that dish's article text.
"""
import json
import os
import re
import sys
import time
import urllib.parse
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
CACHE = os.path.join(HERE, "raw", "articles.json")
UA = {"User-Agent": "dishlang-dataset-builder/1.0 (research dataset; stdlib)"}
RAW = "https://en.wikipedia.org/w/index.php?"


def get_raw(title, tries=3):
    url = RAW + urllib.parse.urlencode({"title": title.replace(" ", "_"), "action": "raw"})
    for attempt in range(tries):
        try:
            req = urllib.request.Request(url, headers=UA)
            with urllib.request.urlopen(req, timeout=45) as r:
                return r.read().decode("utf-8", "replace")
        except urllib.error.HTTPError as e:
            if e.code == 404:
                return None
            if attempt == tries - 1:
                print("ERR", title, e, file=sys.stderr)
                return None
            time.sleep(2.0 * (attempt + 1))
        except Exception as e:
            if attempt == tries - 1:
                print("ERR", title, e, file=sys.stderr)
                return None
            time.sleep(2.0 * (attempt + 1))
    return None


def resolve(title, depth=0):
    text = get_raw(title)
    if text is None or depth > 3:
        return text
    m = re.match(r"\s*#REDIRECT\s*\[\[([^\]|#]+)", text, re.I)
    if m:
        target = m.group(1).strip()
        resolved = resolve(target, depth + 1)
        return resolved if resolved is not None else text
    return text


def main(titles_path):
    titles = [l.strip() for l in open(titles_path, encoding="utf-8") if l.strip()]
    cache = {}
    if os.path.exists(CACHE):
        with open(CACHE, encoding="utf-8") as fh:
            cache = json.load(fh)
    todo = [t for t in dict.fromkeys(titles) if not cache.get(t)]
    print("to fetch", len(todo))
    for i, t in enumerate(todo, 1):
        text = resolve(t)
        cache[t] = text
        if text is None:
            print("MISSING", t)
        if i % 20 == 0:
            save(cache)
            print("...", i)
        time.sleep(0.4)
    save(cache)
    missing = [t for t in dict.fromkeys(titles) if not cache.get(t)]
    print("done; still missing:", missing)


def save(cache):
    tmp = CACHE + ".tmp"
    with open(tmp, "w", encoding="utf-8") as fh:
        json.dump(cache, fh, ensure_ascii=False)
    os.replace(tmp, CACHE)


if __name__ == "__main__":
    main(sys.argv[1])
