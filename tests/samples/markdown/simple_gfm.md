# Simple Test Case for [Github Flavored Markdown](https://github.github.com/gfm/)

This file serves as a basic test case for markdown which adheres to the *gfm* flavor.

## Unordered List
* An unordered 
* list of
* bullet points.

## Ordered List
1. An
2. ordered
3. list.

## Rich Text
Some words in this text are **bold**, *italic* or _italic in another way_. Additionally
here is an [inline link](https://example.com) and an explicit one: https://example.com.

## Instructions
### HTML
This file can be converted to **HTML** using:
```bash
html_to_pdf_cli -i tests/samples/markdown/simple_gfm.md html --markdown-flavor github-flavored
```

### PDF
This file can be converted to **PDF** using:
```bash
html_to_pdf_cli -i tests/samples/markdown/simple_gfm.md pdf --format A4 --markdown-flavor github-flavored
```