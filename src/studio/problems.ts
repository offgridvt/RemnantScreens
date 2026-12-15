// Notes a part of the studio that couldn't be drawn in the app's log, so a
// problem report shows it. Only the part's name and the error's own words
// go to the log, never the church's content, and each one only once while
// the app runs.

import { api } from "../shared/api";

const noted = new Set<string>();

/** The error's own words, as "TypeError: …". */
export function problemText(e: unknown): string {
  return e instanceof Error ? `${e.name}: ${e.message}` : String(e);
}

export function noteProblem(part: string, e: unknown) {
  const problem = problemText(e);
  console.error(`${part}:`, e);
  const key = `${part}\n${problem}`;
  if (noted.has(key)) return;
  noted.add(key);
  api.noteStudioProblem(part, problem).catch(() => {});
}
