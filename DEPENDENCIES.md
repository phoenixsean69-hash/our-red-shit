# Red Shift Offline Distribution

## Development dependencies
Node.js, npm, Rust, Cargo and MSVC are build tools.

## Production dependencies
Bundle Python and its standard library.
Bundle a Java runtime and compiler.
Bundle GCC and G++ with required libraries.
Bundle the MIPS simulation engine.
Bundle the .NET SDK and VB.NET requirements.
Bundle Node.js for JavaScript execution.
Bundle the offline web rendering runtime.
Bundle Monaco Editor and local assets.

Do not depend on globally installed language tools.
Resolve runtime executables using controlled paths.

## Acceptance test
Install on a clean Windows x64 computer.
Disable internet and LAN connectivity.
Do not install separate programming tools.
Execute a valid program in every supported language.
Generate and verify an examination ZIP.

Review redistribution licences for every bundled
runtime, library and font before release.