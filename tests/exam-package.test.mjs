import test from "node:test";
import assert from "node:assert/strict";

import {
  parseExamPackage,
  totalMarks,
  LANGUAGES
} from "../src/core/exam-package.ts";

function fixture() {
  return {
    format: "redshift.exam.draft",
    version: 1,
    examId: "DEVELOPMENT_001",
    moduleCode: "DEV101",
    title: "Package validation exercise",
    durationMinutes: 120,
    allowedLanguages: [...LANGUAGES],
    instructions: "Complete the programming questions.",
    questions: [{
      id: "Q1",
      title: "Arithmetic",
      prompt: "Write a program to add two integers.",
      marks: 10,
      language: "python"
    }]
  };
}

const parse = value => parseExamPackage(JSON.stringify(value));

test("Accept valid examination package", () => {
  const result = parse(fixture());
  assert.equal(result.questions.length, 1);
  assert.equal(totalMarks(result), 10);
});

test("Recognize every supported language", () => {
  for (const language of LANGUAGES) {
    const value = fixture();
    value.questions[0].language = language;
    assert.equal(parse(value).questions[0].language, language);
  }
});

test("Reject malformed JSON", () => {
  assert.throws(() => parseExamPackage("{"));
});

test("Reject unsupported versions", () => {
  const value = fixture();
  value.version = 99;
  assert.throws(() => parse(value));
});

test("Reject invalid duration", () => {
  const value = fixture();
  value.durationMinutes = -1;
  assert.throws(() => parse(value));
});

test("Reject unsupported languages", () => {
  const value = fixture();
  value.allowedLanguages = ["unknown"];
  assert.throws(() => parse(value));
});

test("Reject prohibited question language", () => {
  const value = fixture();
  value.allowedLanguages = ["java"];
  assert.throws(() => parse(value));
});

test("Reject duplicate question identifiers", () => {
  const value = fixture();
  value.questions.push({ ...value.questions[0] });
  assert.throws(() => parse(value));
});

test("Reject negative marks", () => {
  const value = fixture();
  value.questions[0].marks = -10;
  assert.throws(() => parse(value));
});

test("Reject empty questions", () => {
  const value = fixture();
  value.questions = [];
  assert.throws(() => parse(value));
});

test("Reject unexpected verification fields", () => {
  const value = fixture();
  value.verified = true;
  assert.throws(() => parse(value));
});

test("Reject oversized package", () => {
  assert.throws(() =>
    parseExamPackage(" ".repeat(1024 * 1024 + 1))
  );
});

test("Reject missing question text", () => {
  const value = fixture();
  value.questions[0].prompt = "";

  assert.throws(
    () => parse(value),
    /Question 1 prompt/
  );
});

test("Reject whitespace-only question text", () => {
  const value = fixture();
  value.questions[0].prompt = "     ";

  assert.throws(
    () => parse(value),
    /Question 1 prompt/
  );
});

test("Accept complete question text", () => {
  const value = fixture();
  value.questions[0].prompt =
    "Write a program to calculate the factorial of an integer.";

  assert.equal(
    parse(value).questions[0].prompt,
    value.questions[0].prompt
  );
});