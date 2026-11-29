# Annotated source and six-agent implementation references

Updated 2026-10-27. Maintained Rust modules, shared types, major GTK callbacks, native stylesheet and helper scripts now explain purpose, inputs/results, callers and threading/side effects.

The Mac delivery folder is /Users/Vontrell/Documents/LCARS-Project-Plan-2026-10-27. Each agents/AGENT-N.md ends with its task/BR-to-code map; code-reference/FUNCTION-INDEX.md covers all 186 Rust functions. code-reference/README.md explains Rust notation using C++/Python comparisons and traces runtime data flow. source snapshots and exact file/line references match the Fedora tree at delivery; later edits can shift lines.

code-reference/VALIDATION-AND-FIXES.md records the user-authorized Arrange save/Cancel/Home and nonblocking structured network diagnostic fixes, before/after regressions, final checks and installed release. Five explicit GTK suites and 40 ordinary tests passed. Remaining original hardware, aesthetic, session and external-app scope gates are not closed by this documentation.

Read the actual current source in this Fedora project; the Mac source copy is a reference snapshot, not an independent working tree. Original pre-annotation source and verification evidence are retained in the Mac folder. Generated Cargo.lock/dependency outputs and historical backups were not manually annotated. No new commit or remote push was made for this pass.
