import glob, os, shutil
from PIL import Image
RES = "android/app/src/main/res"
logo = Image.open("resources/logo.png").convert("RGBA")
for p in glob.glob(RES + "/**/splash.png", recursive=True):
    w, h = Image.open(p).size
    c = Image.new("RGBA", (w, h), (15, 15, 15, 255))
    s = int(min(w, h) * 0.3)
    lg = logo.resize((s, s), Image.LANCZOS)
    c.paste(lg, ((w - s) // 2, (h - s) // 2), lg)
    c.convert("RGB").save(p)
for d in glob.glob("resources/res/*"):
    dst = os.path.join(RES, os.path.basename(d))
    os.makedirs(dst, exist_ok=True)
    for f in glob.glob(d + "/*"):
        shutil.copy(f, dst)
os.makedirs(RES + "/values", exist_ok=True)
open(RES + "/values/ic_launcher_background.xml", "w").write(
    '<?xml version="1.0" encoding="utf-8"?>\n<resources>\n    <color name="ic_launcher_background">#E62117</color>\n</resources>\n')
print("assets patched")
