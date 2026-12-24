// Where each document starts in the workspace's page stack. The native model
// only suggests boundaries: nothing here changes the project.
import type { OcrPage, OcrProject } from "./model";
import { joinRegionText } from "./text";

export interface DocumentPageInput { image_path: string; text: string; }
export interface FoundDocuments {
  page_count: number;
  /** Page numbers count the sent pages, start at 1 and include both ends. */
  documents: { first_page: number; last_page: number; start_probability: number }[];
  /** Pages without recognized text; their boundaries rest on the picture. */
  pages_without_text: number;
}
export interface PageDocument { pageIds: string[]; label: string; startProbability: number; }

/** Pages left out of the output are not part of the stack. */
export function documentPages(project: OcrProject): OcrPage[] {
  return project.pages.filter((page) => !page.excluded);
}

export function documentPageInput(page: OcrPage): DocumentPageInput {
  return { image_path: page.imagePath, text: joinRegionText(page.regions.filter((r) => !r.excluded && r.kind !== "picture")) };
}

/** `[1,2,3,5]` as `1–3, 5`. */
export function pageLabel(numbers: readonly number[]): string {
  const parts: string[] = [];
  for (let i = 0; i < numbers.length; i++) {
    const first = numbers[i];
    while (i + 1 < numbers.length && numbers[i + 1] === numbers[i] + 1) i++;
    parts.push(first === numbers[i] ? `${first}` : `${first}–${numbers[i]}`);
  }
  return parts.join(", ");
}

/** Turn a result into page selections. Returns null when the page stack changed
 * since the request, or when the result does not cover every sent page once. */
export function pageDocuments(project: OcrProject, sentIds: readonly string[], found: FoundDocuments): PageDocument[] | null {
  const current = documentPages(project);
  if (current.length !== sentIds.length || current.some((page, i) => page.id !== sentIds[i])) return null;
  const position = new Map(project.pages.map((page, i) => [page.id, i + 1]));
  const documents: PageDocument[] = [];
  let next = 1;
  for (const { first_page, last_page, start_probability } of found.documents) {
    if (first_page !== next || last_page < first_page || last_page > sentIds.length) return null;
    const pageIds = sentIds.slice(first_page - 1, last_page);
    documents.push({ pageIds: [...pageIds], label: pageLabel(pageIds.map((id) => position.get(id)!)), startProbability: start_probability });
    next = last_page + 1;
  }
  return next === sentIds.length + 1 ? documents : null;
}
