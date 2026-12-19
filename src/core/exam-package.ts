export const LANGUAGES = [
  "python",
  "java",
  "c",
  "cpp",
  "mips",
  "vbnet",
  "html",
  "css",
  "javascript"
] as const;

export type Language = typeof LANGUAGES[number];

export const LANGUAGE_NAMES: Record<Language, string> = {
  python: "Python",
  java: "Java",
  c: "C",
  cpp: "C++",
  mips: "MIPS Assembly",
  vbnet: "Visual Basic .NET",
  html: "HTML",
  css: "CSS",
  javascript: "JavaScript"
};

export const MAX_PACKAGE_BYTES = 1024 * 1024;

export interface ExamQuestion {
  id: string;
  title: string;
  prompt: string;
  marks: number;
  language: Language;
}

export interface ExamPackage {
  format: "redshift.exam.draft";
  version: 1;
  examId: string;
  moduleCode: string;
  title: string;
  durationMinutes: number;
  allowedLanguages: Language[];
  instructions: string;
  questions: ExamQuestion[];
}

function reject(message: string): never {
  throw new Error(message);
}

function record(value: unknown, label: string): Record<string, unknown> {
  if (!value || typeof value !== "object" || Array.isArray(value)) {
    reject(`${label} must be an object.`);
  }

  return value as Record<string, unknown>;
}

function exactKeys(
  value: Record<string, unknown>,
  keys: string[],
  label: string
) {
  for (const key of Object.keys(value)) {
    if (!keys.includes(key)) {
      reject(`${label} contains unsupported field: ${key}`);
    }
  }
}

function requiredText(
  value: unknown,
  label: string,
  max: number
): string {
  if (
    typeof value !== "string" ||
    !value.trim() ||
    value.length > max
  ) {
    reject(`${label} must contain 1-${max} characters.`);
  }

  return value.trim();
}

function integer(
  value: unknown,
  label: string,
  min: number,
  max: number
): number {
  if (
    typeof value !== "number" ||
    !Number.isSafeInteger(value) ||
    value < min ||
    value > max
  ) {
    reject(`${label} must be an integer from ${min} to ${max}.`);
  }

  return value;
}

function language(value: unknown): Language {
  if (
    typeof value !== "string" ||
    !LANGUAGES.includes(value as Language)
  ) {
    reject("Unsupported programming language.");
  }

  return value as Language;
}

export function parseExamPackage(source: string): ExamPackage {
  if (new TextEncoder().encode(source).byteLength > MAX_PACKAGE_BYTES) {
    reject("Examination package exceeds the 1 MiB limit.");
  }

  let parsed: unknown;

  try {
    parsed = JSON.parse(source);
  } catch {
    reject("Examination package contains invalid JSON.");
  }

  const data = record(parsed, "Examination");

  exactKeys(data, [
    "format",
    "version",
    "examId",
    "moduleCode",
    "title",
    "durationMinutes",
    "allowedLanguages",
    "instructions",
    "questions"
  ], "Examination");

  if (data.format !== "redshift.exam.draft" || data.version !== 1) {
    reject("Unsupported Red Shift package format or version.");
  }

  const examId = requiredText(data.examId, "Examination ID", 80);
  const moduleCode = requiredText(data.moduleCode, "Module code", 40);
  const title = requiredText(data.title, "Examination title", 200);

  if (!/^[A-Za-z0-9_-]+$/.test(examId)) {
    reject("Examination ID contains unsupported characters.");
  }

  const durationMinutes = integer(
    data.durationMinutes, "Duration", 1, 720
  );

  if (
    !Array.isArray(data.allowedLanguages) ||
    data.allowedLanguages.length === 0 ||
    data.allowedLanguages.length > LANGUAGES.length
  ) {
    reject("At least one supported language is required.");
  }

  const allowedLanguages = data.allowedLanguages.map(language);

  if (new Set(allowedLanguages).size !== allowedLanguages.length) {
    reject("Duplicate languages are not permitted.");
  }

  const instructions = requiredText(
    data.instructions, "Instructions", 20000
  );

  if (
    !Array.isArray(data.questions) ||
    data.questions.length === 0 ||
    data.questions.length > 100
  ) {
    reject("An examination must contain 1-100 questions.");
  }

  const ids = new Set<string>();

  const questions = data.questions.map((value, index): ExamQuestion => {
    const label = `Question ${index + 1}`;
    const question = record(value, label);

    exactKeys(question, [
      "id", "title", "prompt", "marks", "language"
    ], label);

    const id = requiredText(question.id, `${label} ID`, 80);

    if (!/^[A-Za-z0-9_-]+$/.test(id)) {
      reject(`${label} has an invalid ID.`);
    }

    if (ids.has(id)) {
      reject(`Duplicate question ID: ${id}`);
    }

    ids.add(id);

    const selectedLanguage = language(question.language);

    if (!allowedLanguages.includes(selectedLanguage)) {
      reject(`${label} uses a language not permitted in this examination.`);
    }

    return {
      id,
      title: requiredText(question.title, `${label} title`, 200),
      prompt: requiredText(question.prompt, `${label} prompt`, 30000),
      marks: integer(question.marks, `${label} marks`, 1, 1000),
      language: selectedLanguage
    };
  });

  return {
    format: "redshift.exam.draft",
    version: 1,
    examId,
    moduleCode,
    title,
    durationMinutes,
    allowedLanguages,
    instructions,
    questions
  };
}

export function totalMarks(exam: ExamPackage): number {
  return exam.questions.reduce(
    (total, question) => total + question.marks, 0
  );
}