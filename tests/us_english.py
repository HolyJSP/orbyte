"""Everything a person can read is in US English. Run from the project folder: python3 tests/us_english.py"""
import glob, re, sys
UK = re.compile(r"\b(\w*(colour|favourite|behaviour|neighbour|honour|labour|rumour|flavour|humour)\w*|\w+isation|(real|organ|optim|custom|recogn|minim|maxim|normal|synchron|initial|util|summar|prior|apolog)is(e|es|ed|ing)|centre\w*|licence|grey\w*|cancell(ed|ing)|labell(?!edby)\w+|travell\w+|towards|whilst|learnt|judgement|fulfil|enrol|catalogue|dialogue|programme|cheque|defence|(isn't|doesn't|not|no) [^.<>\"]{0,40}any more(?! \w))\b", re.I)
bad = 0
for p in ["app/src/*.*", "core/src/*.rs", "vcam/src/*.rs", "ui/*.*", "ui/docs/*", "ui/plugin/**/*.*", "installer/*.nsi", "README.md", "RELEASE-NOTES.txt"]:
    for f in glob.glob(p, recursive=True):
        if re.search(r"\.min\.js|\.(woff2|png|ico|svg)$", f):
            continue
        for n, line in enumerate(open(f, encoding="utf8"), 1):
            for m in UK.finditer(line):
                bad += 1
                print(f"{f}:{n}: {m[0]}")
for f in ["ui/app.js", "ui/report.js", "ui/editor.js"]:
    if re.search(r"toLocale\w*String\((\)|\[\])|DateTimeFormat\((\)|undefined)", open(f, encoding="utf8").read()):
        bad += 1
        print(f"{f}: a date or number follows the PC's language")
print("US English:", "OK" if not bad else f"{bad} to fix")
sys.exit(bool(bad))
