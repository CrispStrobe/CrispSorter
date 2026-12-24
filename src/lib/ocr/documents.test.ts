import { describe, expect, it } from "vitest";
import { documentPageInput, documentPages, pageDocuments, pageLabel, type FoundDocuments } from "./documents";
import { addDocument, applyRecognition, createProject, movePage, updatePage } from "./model";

const image = (n: number) => ({ image_path: `/p${n}.png`, width: 100, height: 100 });
function stack(count: number) {
  return addDocument(createProject("Stack"), {
    source_uri: "/stack.pdf", name: "stack.pdf", pages: Array.from({ length: count }, (_, i) => image(i + 1)),
  });
}
const found = (...ranges: [number, number][]): FoundDocuments => ({
  page_count: ranges.at(-1)?.[1] ?? 0, pages_without_text: 0,
  documents: ranges.map(([first_page, last_page]) => ({ first_page, last_page, start_probability: 0.9 })),
});
const ids = (project: ReturnType<typeof stack>) => documentPages(project).map((page) => page.id);

describe("finding documents in a page stack", () => {
  it("labels runs and gaps of pages", () => {
    expect(pageLabel([1, 2, 3, 5])).toBe("1–3, 5");
    expect(pageLabel([4])).toBe("4");
    expect(pageLabel([])).toBe("");
  });

  it("selects the pages of each document", () => {
    const project = stack(4);
    const sent = ids(project);
    const documents = pageDocuments(project, sent, found([1, 3], [4, 4]))!;
    expect(documents.map((d) => d.pageIds)).toEqual([sent.slice(0, 3), sent.slice(3)]);
    expect(documents.map((d) => d.label)).toEqual(["1–3", "4"]);
  });

  it("skips excluded pages but keeps the page numbers the user sees", () => {
    let project = stack(4);
    project = updatePage(project, project.pages[1].id, { excluded: true });
    const documents = pageDocuments(project, ids(project), found([1, 2], [3, 3]))!;
    expect(documents.map((d) => d.label)).toEqual(["1, 3", "4"]);
    expect(documents.flatMap((d) => d.pageIds)).not.toContain(project.pages[1].id);
  });

  it("drops a result once pages moved or were excluded", () => {
    const project = stack(3);
    const sent = ids(project);
    const result = found([1, 1], [2, 3]);
    expect(pageDocuments(movePage(project, project.pages[0].id, 1), sent, result)).toBeNull();
    expect(pageDocuments(updatePage(project, project.pages[2].id, { excluded: true }), sent, result)).toBeNull();
  });

  it("refuses ranges with gaps, overlaps or missing pages", () => {
    const project = stack(3);
    const sent = ids(project);
    for (const bad of [found([1, 1], [3, 3]), found([1, 2], [2, 3]), found([1, 2]), found([1, 4]), found()])
      expect(pageDocuments(project, sent, bad)).toBeNull();
  });

  it("sends the reviewed text and current picture of a page", () => {
    let project = stack(1);
    project = applyRecognition(project, project.pages[0].id, {
      width: 100, height: 100, regions: [
        { text: "INVOICE", x: 0, y: 0, w: 50, h: 10 },
        { text: "Page 1 of 2", x: 0, y: 80, w: 50, h: 10 },
      ],
    });
    expect(documentPageInput(project.pages[0])).toEqual({ image_path: "/p1.png", text: "INVOICE\nPage 1 of 2" });
  });
});
