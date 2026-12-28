import sys, time, urllib.parse, urllib.request
UA = {"User-Agent": "dishlang-dataset-builder/1.0 (research)"}
titles = ["Njeguški pršut", "Pepián", "Vepřo knedlo zelo", "Shisanyama", "Kapana (dish)",
          "Panipopo", "Bissau-Guinean cuisine", "Comorian cuisine"]
for t in titles:
    url = "https://en.wikipedia.org/w/index.php?" + urllib.parse.urlencode(
        {"title": t.replace(" ", "_"), "action": "raw"})
    try:
        req = urllib.request.Request(url, headers=UA)
        with urllib.request.urlopen(req, timeout=30) as r:
            body = r.read().decode('utf-8', 'replace')
        print("OK  ", t, len(body), body[:80].replace("\n", " "))
    except Exception as e:
        print("ERR ", t, e)
    time.sleep(1.2)
