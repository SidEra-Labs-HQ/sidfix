+++
id = "python-unicode-charmap-codec"
title = "UnicodeDecodeError: 'charmap' codec can't decode byte"
tools = ["python", "python3"]
platforms = ["windows"]
match = [
  '''Unicode(?P<direction>Decode|Encode)Error: '(?P<codec>charmap|cp\d+|gbk|mbcs)' codec can't (?:decode byte|encode character)''',
]
examples = [
  '''
Traceback (most recent call last):
  File "C:\Users\me\project\read.py", line 2, in <module>
    text = f.read()
  File "C:\Program Files\Python312\Lib\encodings\cp1252.py", line 23, in decode
    return codecs.charmap_decode(input,self.errors,decoding_table)[0]
UnicodeDecodeError: 'charmap' codec can't decode byte 0x9d in position 2045: character maps to <undefined>
''',
  "UnicodeDecodeError: 'gbk' codec can't decode byte 0xad in position 12: illegal multibyte sequence",
  "UnicodeEncodeError: 'charmap' codec can't encode character '\\u2713' in position 0: character maps to <undefined>",
]
+++

## What happened

Python on Windows read or wrote text using your system's legacy code page (`{codec}`) instead of UTF-8. The file or output contains characters that code page doesn't have. Usually you opened a UTF-8 file with `open()` and no `encoding=`, or printed emoji or symbols to a file or pipe.

## Fix

Say the encoding explicitly whenever you open a text file:

```python
with open("data.txt", encoding="utf-8") as f:
    text = f.read()
```

The same applies to `pathlib.Path.read_text(encoding="utf-8")`, `csv` files, and `pandas.read_csv(..., encoding="utf-8")`. If the file came from Excel and starts with a BOM, use `encoding="utf-8-sig"`.

For code you can't change, turn on UTF-8 mode for the whole interpreter:

```powershell
$env:PYTHONUTF8 = "1"      # this terminal only
python script.py

python -X utf8 script.py   # one run
```

To make it permanent, set `PYTHONUTF8=1` as a user environment variable in Windows settings.

If the file really isn't UTF-8 (an old export, a file from another locale), find out its actual encoding and pass that instead. `errors="replace"` will get you past the error, but it silently swaps unreadable characters for `?` or `�`, so use it only when you don't care about those characters.

## Why

Before Python 3.15, `open()` without `encoding=` uses the locale's preferred encoding, which on most Windows machines is cp1252 (shown as 'charmap') or a regional code page like gbk. Byte values that code page can't map raise this error. Python 3.15 makes UTF-8 mode the default (PEP 686).
