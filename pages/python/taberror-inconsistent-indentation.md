+++
id = "python-taberror-inconsistent-indentation"
title = "TabError: inconsistent use of tabs and spaces in indentation"
tools = ["python", "python3"]
match = [
  'TabError: inconsistent use of tabs and spaces in indentation',
]
examples = [
  '''
  File "/home/me/project/app.py", line 7
    return total
TabError: inconsistent use of tabs and spaces in indentation
''',
]
+++

## What happened

One block in your file is indented with a mix of tab characters and spaces. It looks fine in your editor, but Python can't tell how deep the line is meant to be. This often happens after pasting code from a website or another editor.

## Fix

Convert the whole file to spaces. Python's style is 4 spaces per level.

- VS Code: open the Command Palette and run "Convert Indentation to Spaces". Click "Spaces: 4" in the status bar to set it for the file.
- PyCharm: Edit > Convert Indents > To Spaces.
- Vim: `:set expandtab` then `:retab`.

To find the bad lines:

```sh
python -m tabnanny app.py
```

Or let a formatter rewrite everything with consistent spaces:

```sh
pipx run black app.py
# or
uvx ruff format app.py
```

Turn on "render whitespace" in your editor if you want to see tabs and spaces from now on.

## Why

Python 3 refuses to guess how wide a tab is when tabs and spaces are mixed in a way that changes meaning. Python 2 treated a tab as 8 columns, which caused silent bugs, so Python 3 made it an error.
