"""One-shot helper: put a link to the uncertainty guide under the uncertainty heading of each language page."""
import sys
from pathlib import Path

URL = "https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/numbers-with-an-uncertainty.md"
SENTENCE = (
    "The [guide on numbers with an uncertainty](" + URL + ") says when to use this, what `std_dev` means "
    "and how a warning looks.\n"
)
PAGES = {
    "python/README.md": "## Measured inputs",
    "r/README.md": "## Measured inputs",
    "java/README.md": "## Numbers with an uncertainty",
    "docs/c-api.md": "## Numbers with an uncertainty",
    "docs/excel.md": "## Uncertainty",
    "docs/matlab.md": "## Numbers with an uncertainty",
    "docs/perl.md": "## Numbers with an uncertainty",
    "docs/ada.md": "## Inputs with an uncertainty",
    "docs/python.md": "## Measured inputs",
    "docs/excel-xll.md": "## Uncertainty",
    "docs/go.md": "## Uncertainty",
}


def main(root: Path) -> None:
    """Insert the sentence after the heading of each page, once."""
    for name, heading in PAGES.items():
        path = root / name
        text = path.read_text(encoding="utf-8")
        if URL in text:
            continue
        marker = "\n" + heading + "\n"
        if marker not in text:
            sys.exit("no heading in " + name)
        text = text.replace(marker, marker + "\n" + SENTENCE, 1)
        path.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
