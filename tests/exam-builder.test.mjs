import test from "node:test";
import assert from "node:assert/strict";

import {
  createDraft,
  createQuestion,
  serializeDraft
} from "../src/core/exam-builder.ts";

import {
  parseExamPackage,
  totalMarks
} from "../src/core/exam-package.ts";

function completeDraft() {
  return {
    ...createDraft(),
    examId: "DEV_001",
    moduleCode: "DEV101",
    title: "Package round-trip test",
    allowedLanguages: ["python", "java"],
    instructions: "Complete both questions.",
    questions: [
      {
        ...createQuestion([], "python"),
        title: "Arithmetic",
        prompt: "Add two integers.",
        marks: 10
      },
      {
        id: "Q2",
        title: "Arrays",
        prompt: "Calculate the sum of an array.",
        marks: 15,
        language: "java"
      }
    ]
  };
}

test("New draft cannot be exported incomplete", () => {
  assert.throws(() => serializeDraft(createDraft()));
});

test("Question identifiers remain unique", () => {
  const first = createQuestion([], "python");
  const second = createQuestion([first], "python");
  assert.notEqual(first.id, second.id);
});

test("Exported package passes Student Edition parser", () => {
  const exam = completeDraft();
  const imported = parseExamPackage(serializeDraft(exam));
  assert.deepEqual(imported, exam);
  assert.equal(totalMarks(imported), 25);
});

test("Export rejects invalid marks", () => {
  const exam = completeDraft();
  exam.questions[0].marks = -1;
  assert.throws(() => serializeDraft(exam));
});

test("Export rejects disallowed language", () => {
  const exam = completeDraft();
  exam.allowedLanguages = ["python"];
  assert.throws(() => serializeDraft(exam));
});

test("Export cannot claim authentication", () => {
  const exam = completeDraft();
  exam.verified = true;
  assert.throws(() => serializeDraft(exam));
});