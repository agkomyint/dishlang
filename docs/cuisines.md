# Cuisines and taste profiles

A representative set of national dishes, what they are made of, and the taste shape they
occupy. This is the dataset the pantry and the sensory model are built to consume.

## Scope, stated honestly

This is **not all 195 countries**. It is ~50 dishes chosen to cover every continent and every
corner of the taste space, so the model has something real to be exercised against. A
complete list exists — Wikipedia's [National dish](https://en.wikipedia.org/wiki/National_dish)
page is the canonical source — but verifying 195 ingredient lists and taste profiles is a
research project, and inventing rows would be worse than a smaller true set.

The format scales: add a row here, add a `.dish` file, and `dish menu` picks it up.

Taste symbols: **Sa** salt · **So** sour · **Sw** sweet · **Um** umami · **Fa** fat ·
**Bi** bitter · **He** heat.

## Africa

| Country | Signature dish | Key ingredients | Taste |
|---|---|---|---|
| Nigeria | Jollof rice | rice, tomato, pepper, onion, oil | Sa Um, low So |
| Ghana | Fufu + groundnut soup | cassava, peanut, tomato | Fa Um |
| Ethiopia | Doro wat | chicken, berbere, onion, butter, egg | He Fa Um |
| Morocco | Tagine | lamb, apricot, almond, cumin, cinnamon | Sw Sa Fa |
| Egypt | Koshari | rice, lentil, pasta, tomato, vinegar | So Um |
| South Africa | Bobotie | minced beef, curry, chutney, egg | Sw Sa Fa |
| Senegal | Thieboudienne | fish, rice, tomato | Um Sa |

## Asia

| Country | Signature dish | Key ingredients | Taste |
|---|---|---|---|
| Japan | Miso soup | miso, dashi, mushroom | Um Sa, no So |
| China | Kung pao chicken | chicken, peanut, chili, vinegar, soy | Sa Um So He |
| India | Khichdi | rice, lentil, ghee, turmeric | Um Fa |
| Thailand | Tom yum | shrimp, lime, chili, fish sauce | So Sa He |
| Vietnam | Pho | beef, rice noodle, anise, fish sauce, lime | Um Sa So |
| Korea | Kimchi | cabbage, chili, garlic, fish sauce | So Sa He |
| Indonesia | Nasi goreng | rice, soy, egg, chili | Um Sa Fa |
| Philippines | Adobo | pork, vinegar, soy, garlic, bay | So Sa Um |
| Iran | Chelow kabab | rice, lamb, saffron, butter | Aroma Sa Fa |
| Turkey | Menemen | egg, tomato, pepper | Um Fa |
| Lebanon | Hummus | chickpea, tahini, lemon, garlic | Um So Fa |
| Israel | Shakshuka | egg, tomato, pepper, cumin | So Um |
| Uzbekistan | Plov | rice, lamb, carrot, cumin | Fa Um |

## Europe

| Country | Signature dish | Key ingredients | Taste |
|---|---|---|---|
| Italy | Pasta al pomodoro | tomato, olive oil, basil, cheese | So Um Fa |
| France | Ratatouille | eggplant, tomato, onion, olive oil | So Um |
| Spain | Paella | rice, saffron, seafood, oil | Sa Um |
| Portugal | Bacalhau | salt cod, potato, olive oil | Sa Um Fa |
| Greece | Greek salad | tomato, feta, olive oil, lemon | So Fa Sa |
| Germany | Sauerbraten | beef, vinegar, spice | So Um |
| Poland | Bigos | cabbage, pork, sausage | So Um Fa |
| Ukraine | Borscht | beet, cabbage, sour cream | So Sw Fa |
| Hungary | Goulash | beef, paprika, onion | Um Aroma |
| United Kingdom | Fish and chips | fish, potato, batter, vinegar | Sa Fa So |
| Ireland | Irish stew | lamb, potato, onion | Um Fa |
| Sweden | Gravlax | salmon, dill, cream | Sa Fa |
| Norway | Fiskesuppe | fish, cream, dill | Sa Fa Um |
| Netherlands | Stamppot | potato, kale, sausage | Fa Sa |
| Belgium | Moules-frites | mussels, wine, potato | Sa Um Fa |
| Switzerland | Fondue | cheese, wine, bread | Sa Fa So |
| Austria | Wiener schnitzel | veal, breadcrumb, lemon | Fa Sa So |

## Americas

| Country | Signature dish | Key ingredients | Taste |
|---|---|---|---|
| United States | Hamburger | beef, bun, cheese, pickle | Sa Fa Um |
| Mexico | Mole poblano | chili, chocolate, tomato, spices | Um Sw He |
| Canada | Poutine | potato, cheese curd, gravy | Sa Fa Um |
| Brazil | Feijoada | bean, pork, rice | Sa Um Fa |
| Argentina | Asado | beef, salt, chimichurri | Sa Fa So |
| Peru | Ceviche | fish, lime, chili, onion | So Sa He |
| Colombia | Ajiaco | chicken, potato, corn, avocado | Um Sa |
| Chile | Pastel de choclo | corn, beef, onion | Sw Um |
| Cuba | Ropa vieja | beef, tomato, pepper | Um Sa |

## Oceania

| Country | Signature dish | Key ingredients | Taste |
|---|---|---|---|
| Australia | Meat pie | beef, pastry | Sa Fa Um |
| New Zealand | Lamb + kumara | lamb, sweet potato | Sa Fa |
| Fiji | Kokoda | fish, coconut, lime | So Fa |
| Samoa | Palusami | taro leaf, coconut cream | Fa Sa |

## What the model says about the whole set

Read the table down the **So** column and a pattern appears: the cuisines with the least acid
are the ones built on rice, stock and soy — Japan, Indonesia, Iran. The ones with the most are
built on fermentation or citrus — Korea, the Philippines, Peru, Greece.

That is the same signal `dish menu` computes, and it is the reason a menu check is useful: a
rice-and-stock meal with no acid is the most common way a dinner comes out flat.

## Using it

Each dish becomes a `.dish` file. Three ship today:

```
examples/jollof-rice.dish    # Nigeria   — Sa Um, low So
examples/miso-soup.dish      # Japan     — Um Sa, almost no So
examples/greek-salad.dish    # Greece    — So Fa Sa, the counterweight
```

Combine them:

```
$ dish menu examples/jollof-rice.dish examples/miso-soup.dish examples/greek-salad.dish

  menu — 3 dishes, 1872 g total

  dish                mass   salt%   acid%    fat%   umami
  JollofRice          677g    1.03    0.15    7.69     1.8
  MisoSoup            740g    1.05    0.03    0.72     8.9
  GreekSalad          455g    0.33    0.60   15.52     5.1

  combined profile
  saltiness   ############........ 0.58
  sourness    #####............... 0.26
  richness    #####............... 0.27
  umami       ##############...... 0.68

  balance
    - balanced: salt, acid, fat and umami are all in range
```

Drop the salad:

```
$ dish menu examples/jollof-rice.dish examples/miso-soup.dish

  balance
    - almost no acid — a squeeze of lemon or a splash of vinegar would lift this
```

That is the feature: **the menu tells you what is missing before you cook it.**

## What this is not

- **Not verified per dish.** The ingredient lists are canonical; the taste numbers come from
  the pantry's per-100 g approximations, not from measuring these specific dishes.
- **Not complete.** ~50 of ~195 countries.
- **Not culturally authoritative.** A national dish is a contested idea; several countries
  have more than one, and regions disagree.
- **Not nutrition.** Salt, acid, sugar and fat here are taste drivers, not a diet analysis.
