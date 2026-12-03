#!/usr/bin/env python3
"""Turn changelog.json into Markdown. `latest` prints the newest version, `all` prints every version."""
import json, sys, os
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
data = json.load(open(os.path.join(root, "changelog.json")))
def block(e, h="##"):
    items = e.get("items", [])
    fixes = [i[6:].strip() for i in items if i.startswith("Fixed:")]
    new = [i for i in items if not i.startswith("Fixed:")]
    out = [f"{h} {e['v']} - {e.get('t','')}" + (f" ({e['d']})" if e.get("d") else ""), ""]
    if new: out += ["**Changes**", ""] + [f"- {i}" for i in new] + [""]
    if fixes: out += ["**Fixes**", ""] + [f"- {i}" for i in fixes] + [""]
    return "\n".join(out)
mode = sys.argv[1] if len(sys.argv) > 1 else "all"
if mode == "latest": print(block(data[0], "###"))
else: print("# Changelog\n\nEvery version of YouTube Sim, newest first. The same list is inside the app under Settings, Changelog.\n\n" + "\n".join(block(e) for e in data))
