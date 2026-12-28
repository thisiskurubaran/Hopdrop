#!/usr/bin/env python3
"""Collect every English text of the apps into en.txt, check that each language
has all of them, and write the few texts that the systems read by themselves.

A language is one file here, such as de.json, from English to its own words. A
new one also needs a line in core/src/words.rs. Run this after changing texts."""

import json
import pathlib
import re
import sys
from xml.sax.saxutils import escape

root = pathlib.Path(__file__).resolve().parent.parent
lang = root / "lang"

# Texts that the code does not name next to t().
OTHERS = """Received|Settings|Advanced|Files|Photos|Folder|Text|Paste|Apps|Blue|Black|Green|Red|Purple|Orange
Send with Hopdrop
Hopdrop finds and connects to your other devices on this network.
Received files are saved in Downloads.
Saves pictures and videos you receive to Photos.
Scan codes shown by your other devices.
The other device declined.|The other device is busy with another transfer.|The other device needs a PIN.|This device needs a PIN.
Too many wrong PINs. Try again later.|A PIN needs 4 to 32 characters.
This device is not allowed, or the code was already used.
The sender is no longer waiting.|That device is not receiving right now.|This device is not receiving right now.
Use a port from 1024 to 65535, except 53418 to 53421.
not connected to a network|could not reach the other device|that device is no longer nearby|no paired device yet
the other device went away|the other device hung up|the other device stopped responding|the connection was cut
something else is already being sent|something else is already being received|these files are already being received
the sender has nothing for this device any more|the sender now offers something else|the sender stopped early|sending stopped
some data arrived damaged; fetching it again|some data arrived damaged; the other device will retry
a file changed after sending started; send it again|a file became shorter while sending|the file changed while sending
there is no text to send|that text is too long; send it as a file|that text is empty or too long
there are no files to send|choose at least one file|cannot send a whole disk|that file could not be opened|cannot save the file|not enough free space
this is not a Hopdrop code|the Hopdrop code is damaged|that is not Hopdrop|too many deliveries at once""".replace("\n", "|").split("|")


def literals(code):
    """Every string with its place. Good enough for our own Swift and Kotlin."""
    return [(m.start(), m[1]) for m in re.finditer(r'"((?:[^"\\]|\\.)*)"', code, re.S)]


def used():
    texts = []
    sources = [*root.glob("apple/Shared/*.swift"), *root.glob("apple/Phone/*.swift"), *root.glob("android/app/src/main/java/**/*.kt")]
    for path in sorted(sources):
        code = path.read_text()
        for place, text in literals(code):
            before = code[code.rfind("\n", 0, place) + 1:place]
            if re.search(r'(?<![\w.])t\((|[^")]*\? |if \([^"]*\) |[^"]*(\?|\)) "[^"]*" (:|else) )$', before):
                texts.append(text)
    texts += OTHERS
    core = root / "core/src"
    texts += re.findall(r'"((?:[^"\\]|\\.)*)"', re.search(r"WITH_VALUE.*?= \[(.*?)\];", (core / "words.rs").read_text(), re.S)[1])
    web = "\n".join(line for line in (core / "web.rs").read_text().splitlines() if not line.strip().startswith("//")).replace("'\"'", "")
    texts += [t for _, t in literals(web) if " " in t and t[:1].isupper() and not re.search(r"[<>={]", t)]
    texts.append("Send to {0}")
    upload = (core / "upload.html").read_text()
    texts += re.findall(r"\[\[(.*?)\]\]", upload) + re.findall(r"say\('(.*?)'\)", upload)
    for page in json.loads((root / "bridge/src/help.json").read_text()):
        texts += [page["title"]] + [s[k] for s in page["sections"] for k in ("title", "text")]
    unique = {}
    for text in texts:
        unique.setdefault(fold(text.replace('\\"', '"')), text.replace('\\"', '"').removesuffix("…"))
    return unique


def fold(text):
    return text.removesuffix("…").lower()


def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    if not path.exists() or path.read_text() != text:
        path.write_text(text)


english = used()
write(lang / "en.txt", "\n".join(t.replace("\n", "\\n") for t in english.values()) + "\n")
if "--list" in sys.argv:
    sys.exit()

known = dict(re.findall(r'"([\w-]+)" "([^"]+)"', (root / "core/src/words.rs").read_text()))
problems = []
languages = {"en": {}}
for code in known:
    path = lang / f"{code}.json"
    words = {fold(k): v for k, v in json.loads(path.read_text()).items()} if path.exists() else {}
    languages[code] = words
    problems += [f"{code}: missing: {english[k]}" for k in english.keys() - words.keys()]
    problems += [f"{code}: no longer used: {k}" for k in words.keys() - english.keys()]
    for key in english.keys() & words.keys():
        if sorted(re.findall(r"\{\d\}", key)) != sorted(re.findall(r"\{\d\}", words[key])) or not words[key].strip():
            problems.append(f"{code}: {english[key]!r} became {words[key]!r}")

ASKED = {
    "NSLocalNetworkUsageDescription": "Hopdrop finds and connects to your other devices on this network.",
    "NSDownloadsFolderUsageDescription": "Received files are saved in Downloads.",
    "NSPhotoLibraryAddUsageDescription": "Saves pictures and videos you receive to Photos.",
    "NSCameraUsageDescription": "Scan codes shown by your other devices.",
}
res = root / "android/app/src/main/res"
for code, words in languages.items():
    own = lambda text: words.get(fold(text), text)
    lines = [f"{key} = {json.dumps(own(text), ensure_ascii=False)};" for key, text in ASKED.items()]
    write(root / f"apple/Shared/Languages/{code}.lproj/InfoPlist.strings", "\n".join(lines) + "\n")
    folder = "values" if code == "en" else "values-" + {"he": "iw", "id": "in"}.get(code, "b+" + code.replace("-", "+"))
    label = escape(own("Send with Hopdrop")).replace("'", "\\'")
    write(res / folder / "send.xml", f'<?xml version="1.0" encoding="utf-8"?>\n<resources>\n    <string name="send_with">{label}</string>\n</resources>\n')
entries = "".join(f'    <locale android:name="{code}" />\n' for code in languages)
write(res / "xml/languages.xml", '<?xml version="1.0" encoding="utf-8"?>\n<locale-config xmlns:android="http://schemas.android.com/apk/res/android">\n' + entries + "</locale-config>\n")

print("\n".join(problems[:60]) or f"All {len(languages)} languages have all {len(english)} texts.")
sys.exit(bool(problems))
