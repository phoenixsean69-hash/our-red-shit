# Red Shift Engineering Instructions

## Technology
Tauri 2
Rust
React
TypeScript
SQLite
Monaco Editor
Windows x64

## Mandatory requirements
The production application must operate fully offline.
No compulsory internet or LAN connection.
No compulsory server infrastructure.
No cloud API dependencies.
No generative AI examination assistance.
No separate programming tool installation by users.
All required runtimes must be bundled.

## Supported languages
Java
C
C++
Python
MIPS Assembly
Visual Basic.NET
HTML
CSS
JavaScript

## Architecture
Independent Student and Lecturer editions.
Rust owns privileged and security-sensitive operations.
React owns presentation and user interaction.
Student code executes in an isolated environment.
Never expose unrestricted shell execution to the UI.
Use least-privilege Tauri permissions.

## Examination integrity
Record authorized examination-session activity only.
Record connectivity and application focus changes.
Record permitted clipboard and device events.
Record source code revision history.
Record compilation and execution history.
Detect monitoring interruptions.
Never treat an individual event as proof of misconduct.

## Submission
Generate standardized ZIP archives.
Include attempted questions and source files.
Include examination metadata and activity logs.
Include a cryptographic manifest and signature.
Protect signing keys from student access.
Verify submissions offline.

## Development discipline
Read DESIGN.md before changing any interface.
Inspect relevant source files before modifying them.
Do not overwrite unrelated working functionality.
Do not introduce unapproved dependencies.
Pin production dependency versions.
Do not execute external reference scripts without review.
Build and test each milestone.
Never report an untested security feature as operational.
Never fabricate application results.