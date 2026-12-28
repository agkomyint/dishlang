# Cuisine dataset

A SQLite database of national dishes for all 195 UN-recognised countries, with
verified ingredient lists and derived taste profiles. Built as research data for
the Dish language (executable recipes).

## Files

| path | what it is |
|---|---|
| `cuisines.db` | the database (5 tables, see schema below) |
| `cuisines.csv` | flattened export, one row per dish–ingredient pair (dishes without ingredients appear once with empty ingredient columns) |
| `build.py` | rebuilds `cuisines.db` and `cuisines.csv` from scratch |
| `fetch_wiki.py` | refreshes the verification corpus `raw/articles.json` from Wikipedia |
| `raw/articles.json` | cached wikitext of every article cited for ingredients (the evidence) |
| `raw/national_dish.wiki` | snapshot of the Wikipedia "National dish" list used for country → dish |

## Rebuild

```
C:\Python312\python.exe data\build.py
```

`build.py` deletes and recreates both output files, so it is idempotent. It needs
only the standard library. If `raw/articles.json` is missing the build still
works but drops every ingredient list (nothing can be verified).

To refresh the corpus first:

```
C:\Python312\python.exe data\fetch_wiki.py titles.txt   # one article title per line
```

## Method

1. **Country → dish.** The "By country" section of
   <https://en.wikipedia.org/wiki/National_dish> (snapshot 2026-12-29) covers 175
   of the 195 countries. The remaining 20 were resolved from their Wikipedia
   cuisine article, or from
   <https://worldpopulationreview.com/country-rankings/countries-national-dishes>
   when no cuisine article makes a claim. Each row's `source_url` records which.
2. **Ingredients.** A candidate list is written per dish from the standard recipe,
   then *machine-checked* against the wikitext of that dish's own Wikipedia
   article. An ingredient whose name does not occur in the article is dropped; a
   list that keeps fewer than two ingredients is dropped entirely and the dish is
   downgraded one confidence level. The build prints every drop.
3. **Taste.** `taste_profiles` is computed from the surviving ingredients'
   `class`/`tags` only — never guessed per dish. Salt/umami/acid/sweet/fat/bitter
   are capped sums of tag counts; heat is `1 - Π(1 - h)` over a per-ingredient
   pungency table (`HEAT` in `build.py`), so a chilli counts and cumin does not.
4. **Deduplication.** `MERGE` in `build.py` folds synonyms onto one canonical
   name (e.g. *maize flour* → *cornmeal*, *kidney beans* → *beans*).

## Schema

```sql
CREATE TABLE countries (iso2 TEXT PRIMARY KEY, name TEXT NOT NULL, region TEXT);
CREATE TABLE dishes (id INTEGER PRIMARY KEY, country_iso2 TEXT NOT NULL REFERENCES countries(iso2),
                     name TEXT NOT NULL, category TEXT, description TEXT, source_url TEXT,
                     confidence TEXT NOT NULL);
CREATE TABLE ingredients (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE, class TEXT, tags TEXT);
CREATE TABLE dish_ingredients (dish_id INTEGER NOT NULL REFERENCES dishes(id),
                               ingredient_id INTEGER NOT NULL REFERENCES ingredients(id),
                               PRIMARY KEY (dish_id, ingredient_id));
CREATE TABLE taste_profiles (dish_id INTEGER PRIMARY KEY REFERENCES dishes(id),
                             salt REAL, sour REAL, sweet REAL, umami REAL, fat REAL,
                             bitter REAL, heat REAL);
```

`confidence` ∈ {high, medium, low}. `ingredients.class` ∈ {Protein, Vegetable,
Grain, Dairy, Fat, Acid, Seasoning, Sweetener, Liquid, Fruit}. `ingredients.tags`
is a comma-separated subset of {salt, umami, acidic, sweet, fat, pungent, bitter,
allergen:sesame, allergen:peanut, allergen:tree_nut, milk_protein, gluten}.

## Caveats

- A dish with a name, description and source but no ingredient rows means the
  cited article does not enumerate ingredients — not that the dish has none.
- Taste values are relative intensities derived from ingredient composition, not
  measured sensory data.
- National dishes are contested; where a country has several the most-cited one
  is used and `confidence` says how firm the attribution is.
