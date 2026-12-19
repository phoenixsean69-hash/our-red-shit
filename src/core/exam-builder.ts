import {
  parseExamPackage
} from "./exam-package.ts";

import type {
  ExamPackage,
  ExamQuestion,
  Language
} from "./exam-package.ts";

export function createDraft(): ExamPackage {
  return {
    format: "redshift.exam.draft",
    version: 1,
    examId: "",
    moduleCode: "",
    title: "",
    durationMinutes: 120,
    allowedLanguages: [],
    instructions: "",
    questions: []
  };
}

export function createQuestion(
  questions: ExamQuestion[],
  language: Language
): ExamQuestion {
  const existing = new Set(questions.map(q => q.id));
  let number = 1;

  while (existing.has(`Q${number}`)) {
    number++;
  }

  return {
    id: `Q${number}`,
    title: "",
    prompt: "",
    marks: 10,
    language
  };
}

export function serializeDraft(exam: ExamPackage): string {
  const validated = parseExamPackage(JSON.stringify(exam));
  const result = JSON.stringify(validated, null, 2);

  // Validate the final serialized bytes as well.
  parseExamPackage(result);

  return result;
}