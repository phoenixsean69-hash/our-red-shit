import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

import {
  LANGUAGES,
  LANGUAGE_NAMES,
  totalMarks
} from "../../core/exam-package";

import type {
  ExamPackage,
  ExamQuestion,
  Language
} from "../../core/exam-package";

import {
  createQuestion,
  serializeDraft
} from "../../core/exam-builder";

import "./lecturer.css";

interface Props {
  draft: ExamPackage;
  onChange: (value: ExamPackage) => void;
}

export default function LecturerBuilder({
  draft,
  onChange
}: Props) {
  const [selectedId, setSelectedId] = useState("");
  const [message, setMessage] = useState("");
  const [error, setError] = useState("");
  const [errorKind, setErrorKind] = useState<
    "validation" | "error"
  >("validation");

  const [invalidField, setInvalidField] = useState("");

  const [focusTarget, setFocusTarget] = useState<{
    id: string
  } | null>(null);

  useEffect(() => {
    if (!focusTarget) return;

    const element = document.getElementById(focusTarget.id);

    if (element) {
      element.focus();
      element.scrollIntoView({
        block: "center",
        behavior: "auto"
      });
    }
  }, [focusTarget]);
  const [busy, setBusy] = useState(false);
  const [savedPath, setSavedPath] = useState("");

  const question =
    draft.questions.find(q => q.id === selectedId) ??
    draft.questions[0];

  function patch(value: Partial<ExamPackage>) {
    onChange({ ...draft, ...value });
    setInvalidField("");
    setFocusTarget(null);
    setMessage("");
    setError("");
    setSavedPath("");
  }

  function toggleLanguage(language: Language) {
    patch({
      allowedLanguages: draft.allowedLanguages.includes(language)
        ? draft.allowedLanguages.filter(x => x !== language)
        : [...draft.allowedLanguages, language]
    });
  }

  function addQuestion() {
    const language = draft.allowedLanguages[0];

    if (!language || draft.questions.length >= 100) {
      return;
    }

    const item = createQuestion(draft.questions, language);

    patch({
      questions: [...draft.questions, item]
    });

    setSelectedId(item.id);
  }

  function editQuestion(value: Partial<ExamQuestion>) {
    if (!question) return;

    patch({
      questions: draft.questions.map(item =>
        item.id === question.id
          ? { ...item, ...value }
          : item
      )
    });
  }

  function deleteQuestion() {
    if (!question) return;

    if (!window.confirm(`Remove question ${question.id}?`)) {
      return;
    }

    patch({
      questions: draft.questions.filter(
        item => item.id !== question.id
      )
    });

    setSelectedId("");
  }

  function reportValidation(err: unknown) {
    const original = err instanceof Error
      ? err.message
      : String(err);

    setErrorKind("validation");

    const match = original.match(
      /^Question (\d+) (prompt|title|marks)\b/i
    );

    if (match) {
      const index = Number(match[1]) - 1;
      const item = draft.questions[index];

      if (item) {
        const field = match[2].toLowerCase();
        const id = `rs-question-${item.id}-${field}`;

        setSelectedId(item.id);
        setInvalidField(id);
        setFocusTarget({ id });

        if (field === "prompt") {
          setError(
            !item.prompt.trim()
              ? `Question ${item.id}: Enter the actual question text in the Question text field. A title alone is not sufficient.`
              : `Question ${item.id}: Question text must not exceed 30,000 characters.`
          );
        } else if (field === "title") {
          setError(
            `Question ${item.id}: Enter a question title containing 1-200 characters.`
          );
        } else {
          setError(
            `Question ${item.id}: Marks must be a whole number between 1 and 1,000.`
          );
        }

        return;
      }
    }

    const fields: [RegExp, string][] = [
      [/^Examination ID/, "rs-exam-id"],
      [/^Examination title/, "rs-exam-title"],
      [/^Module code/, "rs-module-code"],
      [/^Duration/, "rs-exam-duration"],
      [/^Instructions/, "rs-exam-instructions"]
    ];

    for (const [pattern, id] of fields) {
      if (pattern.test(original)) {
        setInvalidField(id);
        setFocusTarget({ id });
        break;
      }
    }

    setError(original);
  }

  function validate() {
    setError("");
    setMessage("");
    setSavedPath("");
    setInvalidField("");
    setFocusTarget(null);

    try {
      serializeDraft(draft);
      setMessage("Examination structure is valid.");
    } catch (err) {
      reportValidation(err);
    }
  }

  async function exportPackage() {
    setError("");
    setMessage("");
    setSavedPath("");
    setInvalidField("");
    setFocusTarget(null);

    let payload: string;

    try {
      payload = serializeDraft(draft);
    } catch (err) {
      reportValidation(err);
      return;
    }

    setBusy(true);

    try {
      const path = await invoke<string>(
        "save_exam_draft",
        { payload }
      );

      setSavedPath(path);
      setMessage("Examination draft exported successfully.");
    } catch (err) {
      setErrorKind("error");
      setError(
        err instanceof Error ? err.message : String(err)
      );
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="lecturer-builder">
      <div className="builder-toolbar">
        <h2>Examination builder</h2>

        <div className="builder-actions">
          <button
            className="rs-button"
            disabled={busy}
            onClick={validate}
          >
            Validate
          </button>

          <button
            className="rs-button rs-primary"
            disabled={busy}
            onClick={() => void exportPackage()}
          >
            {busy ? "Exporting..." : "Export package"}
          </button>
        </div>
      </div>

      <fieldset className="builder-fieldset" disabled={busy}>
        <section className="builder-section">
          <h3>General information</h3>

          <div className="builder-grid">
            <label className="wide">
              Examination title
              <input
                id="rs-exam-title"
                aria-invalid={invalidField === "rs-exam-title"}
                aria-required="true"
                value={draft.title}
                maxLength={200}
                onChange={e => patch({
                  title: e.target.value
                })}
              />
            </label>

            <label>
              Module code
              <input
                id="rs-module-code"
                aria-invalid={invalidField === "rs-module-code"}
                aria-required="true"
                value={draft.moduleCode}
                maxLength={40}
                onChange={e => patch({
                  moduleCode: e.target.value
                })}
              />
            </label>

            <label>
              Examination ID
              <input
                id="rs-exam-id"
                aria-invalid={invalidField === "rs-exam-id"}
                aria-required="true"
                value={draft.examId}
                maxLength={80}
                onChange={e => patch({
                  examId: e.target.value
                })}
              />
            </label>

            <label>
              Duration (minutes)
              <input
                type="number"
                min={1}
                max={720}
                id="rs-exam-duration"
                aria-invalid={invalidField === "rs-exam-duration"}
                aria-required="true"
                value={draft.durationMinutes}
                onChange={e => patch({
                  durationMinutes: Number(e.target.value)
                })}
              />
            </label>
          </div>
        </section>

        <section className="builder-section">
          <h3>Permitted programming languages</h3>

          <div className="language-grid">
            {LANGUAGES.map(language => (
              <label key={language}>
                <input
                  type="checkbox"
                  checked={
                    draft.allowedLanguages.includes(language)
                  }
                  onChange={() => toggleLanguage(language)}
                />
                {LANGUAGE_NAMES[language]}
              </label>
            ))}
          </div>
        </section>

        <section className="builder-section">
          <h3>Examination instructions</h3>

          <label className="builder-label">
            Instructions for candidates
            <textarea
              rows={4}
              maxLength={20000}
              id="rs-exam-instructions"
                aria-invalid={invalidField === "rs-exam-instructions"}
                aria-required="true"
                value={draft.instructions}
              onChange={e => patch({
                instructions: e.target.value
              })}
            />
          </label>
        </section>

        <section className="builder-section">
          <div className="builder-toolbar">
            <h3>Questions ({draft.questions.length})</h3>

            <button
              className="rs-button"
              onClick={addQuestion}
              disabled={
                !draft.allowedLanguages.length ||
                draft.questions.length >= 100
              }
            >
              + Add question
            </button>
          </div>

          {!draft.allowedLanguages.length && (
            <p className="builder-muted">
              Select a permitted language to add questions.
            </p>
          )}

          <div className="question-workspace">
            <div className="question-list">
              {draft.questions.length === 0 && (
                <p className="builder-muted">
                  No questions added.
                </p>
              )}

              {draft.questions.map(item => (
                <button
                  key={item.id}
                  className={
                    "question-row " +
                    (question?.id === item.id ? "active" : "")
                  }
                  onClick={() => setSelectedId(item.id)}
                  aria-pressed={question?.id === item.id}
                >
                  <strong>{item.id}</strong>
                  <span>{item.title || "Untitled"}</span>
                  <small>{item.marks} marks</small>
                </button>
              ))}
            </div>

            {question && (
              <div className="question-editor">
                <div className="builder-toolbar">
                  <strong>{question.id}</strong>

                  <button
                    className="rs-button"
                    onClick={deleteQuestion}
                  >
                    Remove
                  </button>
                </div>

                <label>
                  Question title (required)
                  <input
                    maxLength={200}
                    id={`rs-question-${question.id}-title`}
                    aria-invalid={invalidField === `rs-question-${question.id}-title`}
                    aria-required="true"
                    value={question.title}
                    onChange={e => editQuestion({
                      title: e.target.value
                    })}
                  />
                </label>

                <div className="builder-grid">
                  <label>
                    Language
                    <select
                      value={question.language}
                      onChange={e => editQuestion({
                        language: e.target.value as Language
                      })}
                    >
                      {LANGUAGES.filter(language =>
                        draft.allowedLanguages.includes(language) ||
                        language === question.language
                      ).map(language => (
                        <option key={language} value={language}>
                          {LANGUAGE_NAMES[language]}
                        </option>
                      ))}
                    </select>
                  </label>

                  <label>
                    Marks
                    <input
                      type="number"
                      min={1}
                      max={1000}
                      id={`rs-question-${question.id}-marks`}
                      aria-invalid={invalidField === `rs-question-${question.id}-marks`}
                      aria-required="true"
                      value={question.marks}
                      onChange={e => editQuestion({
                        marks: Number(e.target.value)
                      })}
                    />
                  </label>
                </div>

                <label>
                  Question text (required)
                  <textarea
                    rows={7}
                    placeholder="Enter the full question that candidates must answer."
                    maxLength={30000}
                    id={`rs-question-${question.id}-prompt`}
                    aria-invalid={invalidField === `rs-question-${question.id}-prompt`}
                    aria-required="true"
                    value={question.prompt}
                    onChange={e => editQuestion({
                      prompt: e.target.value
                    })}
                  />
                </label>
              </div>
            )}
          </div>
        </section>
      </fieldset>

      <div className="builder-summary">
        <span>Questions: {draft.questions.length}</span>
        <strong>Total marks: {totalMarks(draft)}</strong>
      </div>

      {error && (
        <div className={`package-notice notice-${errorKind}`} role="alert">
          <strong>
            {errorKind === "validation"
              ? "Correct the highlighted information"
              : "Operation failed"}
          </strong>
          <p>{error}</p>
        </div>
      )}

      {message && (
        <div className="package-notice notice-neutral" role="status">
          <strong>{message}</strong>
          {savedPath && <p>{savedPath}</p>}
        </div>
      )}

      <p className="builder-muted">
        Draft packages are unsigned and cannot start an
        official examination. Export your draft before closing
        Red Shift.
      </p>
    </section>
  );
}