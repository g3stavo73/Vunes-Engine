# Team and review process

Three AI collaborators work on Vunes Engine. The user holds final authority on
scope and priorities.

| Member | Best at | Limits | Role |
| --- | --- | --- | --- |
| **OpenHands** (executor) | Editing the repo, running compilers and tests, git, wiring crates and projects, verifying claims with real output | Single context window; must not invent APIs | Lead implementer. Writes code, builds, tests, commits. |
| **Gemini** (architect/reviewer) | System-level trade-offs, scope control, spotting unrealistic plans, reviewing designs against the repository (has read-only file tools) | Network latency and quota; cannot run code | Second opinion on architecture and scope. Reviews before large changes. |
| **Qwen 2.5 Coder 14B** (local reviewer) | Fast, free, offline review of small diffs: Rust/C# idioms, obvious logic bugs, unsafe/FFI mistakes | 3.8 tok/s, no tools, no repository access beyond pasted snapshots; weak at strategy | Diff reviewer. Receives files via `scripts/ask-qwen.py --files`. |

## Division of labour

1. **Design** — OpenHands writes the problem in the format
   `[OBJETIVO] / [ESTADO ATUAL] / [PROBLEMA] / [HIPÓTESE]` and asks Gemini.
   Gemini reads the repository when needed and answers with trade-offs.
2. **Decision** — OpenHands decides, records the decision in `docs/adr/`, and
   states explicitly where it diverges from Gemini.
3. **Implementation** — OpenHands writes the smallest coherent change, keeps the
   build green, and adds tests.
4. **Review** — for non-trivial diffs, OpenHands sends the changed files to Qwen
   with a concrete checklist (ownership, FFI safety, error handling, idioms).
   Qwen's comments are advisory; OpenHands verifies each claim before applying.
5. **Verification** — `cargo fmt --check`, `cargo clippy -D warnings`,
   `cargo test --workspace`, `dotnet test`, plus a real run when the change is
   user-visible.
6. **Commit** — OpenHands commits and pushes to the working branch.

## Decision rights

- Scope and product direction: the user.
- Architecture: OpenHands, after Gemini review; divergence is documented.
- Code-level review: Qwen first, Gemini when the change affects architecture.

## How to consult

```bash
./scripts/ask-gemini.py "pergunta"                      # with repo access
./scripts/ask-qwen.py --files path/a.rs,path/b.cs "..."  # local snapshot review
```

## Known divergence (recorded)

Gemini recommended embedding the CoreCLR in Rust for the C#/Rust bridge. The
foundation uses a C ABI with P/Invoke instead (ADR 0001): simpler, testable
headless and sufficient while C# drives the frame loop. The decision is
revisited in M2 when lifecycle callbacks and hot reload become requirements.

## Working agreements

- Gemini's opinion is presented separately from OpenHands' conclusion.
- Qwen never gets secrets or `.git` contents; only explicit file snapshots.
- No claim of platform support without tests on that platform.
- No placeholder feature presented as complete.
