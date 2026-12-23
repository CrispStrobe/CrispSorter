#!/usr/bin/env python3
"""Run `crispsorter pdf documents` and `pdf split --documents` on a real stack.

Builds a searchable PDF holding three short documents, then checks the ranges,
the JSON report, and that the written files cover every page once and in order.
The model is installed through the app's own model manager (`--yes`), so this
also checks its registry entry, checksum and non-GGUF file handling.

Needs PyMuPDF for the fixture and the independent reading of the results, and a
CLI built with `--features crispembed,pdf-render,doc-split`.
"""
import argparse
import json
import subprocess
import tempfile
from pathlib import Path

import pymupdf

BODY = ("The parties reviewed the figures for the quarter and agreed the next steps. "
        "Further detail on every item is given in the schedule that follows this section. ")
DOCUMENTS = [
    ("INVOICE", "Invoice number 4711\nDate: 3 March 2024\nBill to: Northwind Traders", "Northwind Traders", 3),
    ("RENTAL AGREEMENT", "Agreement date: 9 May 2023\nLandlord: Fabrikam Housing\nTenant: A. Example", "Fabrikam Housing", 2),
    ("ANNUAL REPORT 2022", "Contoso Cooperative\nPublished: 1 June 2023", "Contoso Cooperative", 4),
]


def make_stack(path: Path) -> list[tuple[int, int]]:
    ranges, pdf, start = [], pymupdf.open(), 1
    for title, details, owner, count in DOCUMENTS:
        for number in range(1, count + 1):
            page = pdf.new_page(width=595, height=842)
            page.insert_text((56, 40), owner, fontsize=8)
            top = 90
            if number == 1:
                page.insert_text((56, 90), title, fontsize=22)
                page.insert_text((56, 125), details, fontsize=11)
                top = 190
            page.insert_textbox((56, top, 540, 780), BODY * (6 if number == 1 else 11), fontsize=11)
            page.insert_text((270, 815), f"Page {number} of {count}", fontsize=9)
        ranges.append((start, start + count - 1))
        start += count
    pdf.save(path)
    return ranges


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, required=True)
    cli = str(parser.parse_args().cli.resolve())

    def run(*args: str) -> str:
        done = subprocess.run([cli, "--yes", *args], capture_output=True, text=True, timeout=300)
        assert done.returncode == 0, f"{args}: exit {done.returncode}\n{done.stdout}\n{done.stderr}"
        return done.stdout

    with tempfile.TemporaryDirectory() as folder:
        stack, out = Path(folder, "stack.pdf"), Path(folder, "split")
        expected = make_stack(stack)
        before = stack.read_bytes()
        spec = ",".join(f"{a}-{b}" for a, b in expected)

        text = run("-f", "text", "pdf", "documents", str(stack)).strip()
        assert text == spec, f"expected {spec}, got {text}"
        report = json.loads(run("-f", "json", "pdf", "documents", str(stack)))
        assert [(d["first_page"], d["last_page"]) for d in report["documents"]] == expected, report
        assert report["page_count"] == expected[-1][1] and report["pages_without_text"] == 0, report
        every = json.loads(run("-f", "json", "pdf", "documents", str(stack), "--cut", "0"))
        assert len(every["documents"]) == expected[-1][1], every

        out.mkdir()
        run("pdf", "split", str(stack), "--documents", "--out-dir", str(out))
        source = [page.get_text() for page in pymupdf.open(stack)]
        written = [[page.get_text() for page in pymupdf.open(path)] for path in sorted(out.glob("*.pdf"))]
        assert sorted(written) == sorted(source[a - 1:b] for a, b in expected), "split files differ from the ranges"
        assert stack.read_bytes() == before, "the source PDF was modified"

        refused = subprocess.run([cli, "pdf", "documents", str(stack), "--cut", "2"], capture_output=True, text=True, timeout=60)
        assert refused.returncode != 0 and "between 0 and 1" in refused.stderr, refused
    print(f"PASS documents {spec}, {len(expected)} files")


if __name__ == "__main__":
    main()
