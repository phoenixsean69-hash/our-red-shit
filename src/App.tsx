import { useState } from "react";
import "./App.css";

type View = "welcome" | "student" | "lecturer";

function Icon({ name }: { name: string }) {
  const paths: Record<string, React.ReactNode> = {
    code: <><path d="m8 6-6 6 6 6M16 6l6 6-6 6M14 4l-4 16"/></>,
    home: <><path d="m3 10 9-7 9 7v10H3z"/><path d="M9 20v-7h6v7"/></>,
    monitor: <><rect x="2" y="3" width="20" height="14" rx="1"/><path d="M12 17v4M7 21h10"/></>,
    lecturer: <><rect x="5" y="4" width="14" height="18" rx="1"/><path d="M9 4V2h6v2M8 12l3 3 5-6"/></>,
    arrow: <path d="m9 6 6 6-6 6"/>,
    back: <path d="m12 5-7 7 7 7M5 12h15"/>,
    drive: <><rect x="3" y="5" width="18" height="14" rx="1"/><path d="M3 14h18M6 17h4"/></>,
    file: <><path d="M6 2h8l4 4v16H6zM14 2v5h5M9 12h6M9 16h6"/></>
  };

  return (
    <svg width="20" height="20" viewBox="0 0 24 24"
      fill="none" stroke="currentColor" strokeWidth="1.6"
      strokeLinecap="round" strokeLinejoin="round"
      aria-hidden="true">
      {paths[name]}
    </svg>
  );
}

const editions = [
  {
    id: "student" as const,
    title: "Student Edition",
    description: "Access and complete practical examinations.",
    icon: "monitor"
  },
  {
    id: "lecturer" as const,
    title: "Lecturer Edition",
    description: "Prepare examinations and assess submissions.",
    icon: "lecturer"
  }
];

function App() {
  const [view, setView] = useState<View>("welcome");

  const navigation = [
    { id: "welcome" as const, label: "Welcome", icon: "home" },
    { id: "student" as const, label: "Student", icon: "monitor" },
    { id: "lecturer" as const, label: "Lecturer", icon: "lecturer" }
  ];

  return (
    <div className="application">
      <aside className="sidebar">
        <div className="brand">
          <Icon name="code" />
          <span>Red Shift</span>
        </div>

        <div className="section-label">WORKSPACE</div>

        <nav aria-label="Main navigation">
          {navigation.map(item => (
            <button
              key={item.id}
              className={`nav-item ${view === item.id ? "selected" : ""}`}
              aria-current={view === item.id ? "page" : undefined}
              onClick={() => setView(item.id)}
            >
              <Icon name={item.icon} />
              {item.label}
            </button>
          ))}
        </nav>

        <div className="sidebar-footer">
          <strong>Red Shift</strong>
          <span>2027 Edition</span>
        </div>
      </aside>

      <section className="main-area">
        <header className="toolbar">
          <span>
            {view === "welcome" ? "Welcome" :
             view === "student" ? "Student Edition" :
             "Lecturer Edition"}
          </span>
        </header>

        <main className="workspace">
          {view === "welcome" ? (
            <div className="content">
              <h1>Welcome to Red Shift</h1>
              <p className="subtitle">
                Offline Coding Examination System
              </p>

              <h2>Select your workspace</h2>

              <div className="edition-list">
                {editions.map(edition => (
                  <button
                    key={edition.id}
                    className="edition-row"
                    onClick={() => setView(edition.id)}
                  >
                    <Icon name={edition.icon} />
                    <span className="edition-text">
                      <strong>{edition.title}</strong>
                      <span>{edition.description}</span>
                    </span>
                    <Icon name="arrow" />
                  </button>
                ))}
              </div>

              <p className="footnote">
                Designed for independent, offline examination operation.
              </p>
            </div>
          ) : (
            <div className="content">
              <button
                className="back-button"
                onClick={() => setView("welcome")}
              >
                <Icon name="back" /> Back to welcome
              </button>

              <h1>
                {view === "student" ? "Student Edition" : "Lecturer Edition"}
              </h1>

              <p className="subtitle">
                {view === "student"
                  ? "Practical examination workspace"
                  : "Examination administration workspace"}
              </p>

              <div className="empty-state">
                <Icon name="file" />
                <h2>
                  {view === "student"
                    ? "No examination loaded"
                    : "No examinations available"}
                </h2>

                <p>
                  {view === "student"
                    ? "Examination package loading is not yet available."
                    : "Examination creation is not yet available."}
                </p>

                <button className="primary-button" disabled>
                  {view === "student"
                    ? "Open examination"
                    : "Create examination"}
                </button>
              </div>
            </div>
          )}
        </main>
      </section>

      <footer className="statusbar">
        <Icon name="drive" />
        <span>Local workspace</span>
        <span className="status-version">Version 0.1.0</span>
      </footer>
    </div>
  );
}

export default App;