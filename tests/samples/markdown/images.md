# Simple Test Case for displaying images
Tests embedding images into the markdown document in different ways.

## Local File
Tests referencing a local file using relative paths.

### PNG
![Local PNG](../images/test_image.png)

### SVG
![Local SVG](../images/test_image.svg)

## Hosted Images
Tests referencing publicly hosted images.

### PNG
![Hosted PNG](https://upload.wikimedia.org/wikipedia/commons/thumb/4/48/Markdown-mark.svg/208px-Markdown-mark.svg.png)

### SVG
![Hosted SVG](https://upload.wikimedia.org/wikipedia/commons/4/48/Markdown-mark.svg)

## Embedded Images
Tests displaying of images that are embedded into the document as [data-URIs](https://en.wikipedia.org/wiki/Data_URI_scheme).

### PNG

![Base64 embedded PNG](data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAABgAAAAYCAIAAABvFaqvAAAACXBIWXMAAAsTAAALEwEAmpwYAAAAIElEQVQ4jWP8z0AdwEQlc0YNGjVo1KBRg0YNGjWIAgAAe6oBL+6pJsYAAAAASUVORK5CYII=)

### SVG

| Base64 | Plain Text |
|---|---|
| ![Base64 embedded SVG](data:image/svg+xml;base64,PHN2ZyBoZWlnaHQ9IjIwMCIgdmlld0JveD0iMCAwIDIwMCAyMDAiIHdpZHRoPSIyMDAiIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyI+PGNpcmNsZSBjeD0iMTAwIiBjeT0iMTAwIiBmaWxsPSJyZWQiIHI9IjEwMCI+PC9jaXJjbGU+PHRleHQgYWxpZ25tZW50LWJhc2VsaW5lPSJtaWRkbGUiIGZvbnQtc2l6ZT0iMTAwIiBmb250LXdlaWdodD0iYm9sZCIgdGV4dC1hbmNob3I9Im1pZGRsZSIgeD0iMTAwIiB5PSIxMDAiPjE8L3RleHQ+PC9zdmc+) | ![Plain Text embedded SVG - Url encoded](data:image/svg+xml,%3Csvg%20height%3D%22200%22%20viewBox%3D%220%200%20200%20200%22%20width%3D%22200%22%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%3E%3Ccircle%20cx%3D%22100%22%20cy%3D%22100%22%20fill%3D%22red%22%20r%3D%22100%22%3E%3C%2Fcircle%3E%3Ctext%20alignment-baseline%3D%22middle%22%20font-size%3D%22100%22%20font-weight%3D%22bold%22%20text-anchor%3D%22middle%22%20x%3D%22100%22%20y%3D%22100%22%3E2%3C%2Ftext%3E%3C%2Fsvg%3E) |

## Instructions
### HTML
This file can be converted to **HTML** using:
```bash
html_to_pdf_cli -i tests/samples/markdown/images.md html --markdown-flavor github-flavored
```

### PDF
This file can be converted to **PDF** using:
```bash
html_to_pdf_cli -i tests/samples/markdown/images.md pdf --format A4 --markdown-flavor github-flavored
```