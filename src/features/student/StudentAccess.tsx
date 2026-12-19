import { useRef, useState } from "react";

import {
  parseExamPackage,
  totalMarks,
  LANGUAGE_NAMES,
  MAX_PACKAGE_BYTES
} from "../../core/exam-package";

import type { ExamPackage } from "../../core/exam-package";

import "./student.css";

export default function StudentAccess() {
  const input = useRef<HTMLInputElement>(null);

  const [exam, setExam] = useState<ExamPackage | null>(null);
  const [filename, setFilename] = useState("");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);

  async function openPackage(file: File) {
    setBusy(true);
    setError("");
    setExam(null);
    setFilename("");

    try {
      if (!file.name.toLowerCase().endsWith(".rsexam")) {
        throw new Error("Select a Red Shift .rsexam file.");
      }

      if (file.size > MAX_PACKAGE_BYTES) {
        throw new Error("Examination package exceeds 1 MiB.");
      }

      const bytes = await file.arrayBuffer();
      const source = new TextDecoder("utf-8", {
        fatal: true
      }).decode(bytes);

      const result = parseExamPackage(source);

      setExam(result);
      setFilename(file.name);
    } catch (err) {
      setError(
        err instanceof Error
          ? err.message
          : "Unable to read examination package."
      );
    } finally {
      setBusy(false);

      if (input.current) {
        input.current.value = "";
      }
    }
  }

  function clearPackage() {
    setExam(null);
    setFilename("");
    setError("");
  }

  return (
    <section className="student-access">
      <h2>Examination access</h2>

      <div className="access-progress" aria-label="Access stages">
        <span aria-current="step">01 Package</span>
        <span>02 Identification</span>
        <span>03 System check</span>
        <span>04 Instructions</span>
      </div>

      <input
        ref={input}
        type="file"
        accept=".rsexam"
        hidden
        onChange={event => {
          const file = event.currentTarget.files?.[0];

          if (file && !busy) {
            void openPackage(file);
          }
        }}
      />

      <div className="package-panel">
        <div className="package-heading">
          <svg
            width="26"
            height="26"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.5"
            aria-hidden="true"
          >
            <path d="M5 2h9l5 5v15H5zM14 2v6h5M9 12h6M9 16h6"/>
          </svg>

          <div>
            <strong>
              {exam ? filename : "No examination package loaded"}
            </strong>

            <p>
              {exam
                ? "Package structure validated."
                : "Select a local Red Shift examination file."}
            </p>
          </div>
        </div>

        <div className="package-actions">
          <button
            className="rs-button rs-primary"
            disabled={busy}
            onClick={() => input.current?.click()}
          >
            {busy ? "Reading..." :
              exam ? "Open another package" : "Browse files"}
          </button>

          {exam && (
            <button
              className="rs-button"
              disabled={busy}
              onClick={clearPackage}
            >
              Remove
            </button>
          )}
        </div>
      </div>

      {error && (
        <div className="package-notice notice-error" role="alert">
          <strong>Package rejected</strong>
          <p>{error}</p>
        </div>
      )}

      {exam && (
        <div className="exam-details" aria-live="polite">
          <h2>Package information</h2>

          <dl>
            <dt>Examination ID</dt>
            <dd>{exam.examId}</dd>

            <dt>Title</dt>
            <dd>{exam.title}</dd>

            <dt>Module</dt>
            <dd>{exam.moduleCode}</dd>

            <dt>Duration</dt>
            <dd>{exam.durationMinutes} minutes</dd>

            <dt>Questions</dt>
            <dd>{exam.questions.length}</dd>

            <dt>Total marks</dt>
            <dd>{totalMarks(exam)}</dd>

            <dt>Languages</dt>
            <dd>
              {exam.allowedLanguages.map(
                value => LANGUAGE_NAMES[value]
              ).join(", ")}
            </dd>

            <dt>Format</dt>
            <dd>Draft / Version 1</dd>

            <dt>Authentication</dt>
            <dd>Not authenticated</dd>
          </dl>

          <div className="package-notice notice-warning">
            <strong>Unsigned examination package</strong>
            <p>
              This file passed structural validation.
              Its origin and authenticity have not been verified.
            </p>
          </div>
        </div>
      )}

      <div className="access-footer">
        <p>
          Examination access requires an authenticated package.
        </p>

        <button className="rs-button rs-primary" disabled>
          Continue
        </button>
      </div>
    </section>
  );
}