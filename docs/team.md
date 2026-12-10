# Team and review process

Three AI collaborators work on Vunes Engine. The user holds final authority on
scope and priorities.

| Member | Best at | Limits | Role |
| --- | --- | --- | --- |
| **OpenHands** (executor) | Editing the repo, running compilers and tests, git, wiring crates and projects, verifying claims with real output | Single context window; must not invent APIs | Lead implementer. Writes code, builds, tests, commits. |
| **Antigravity** (architect/reviewer) | System-level trade-offs, scope control, spotting unrealistic plans; plans in headless mode with the repository checked out | Needs a Gemini API key or a prior interactive Google login; headless tool use requires allow-rules | Second opinion on architecture and scope. Reviews before large changes. |
| **GLM-5.3-Flash** (cloud reviewer) | Deep review of code and plans, 1M context, strong coding; can take several files at once | Needs an API key and network; costs cents per review | Third opinion on diffs and design. Receives files via `scripts/ask-glm.py --files`. |
| **Qwen 2.5 Coder 14B** (offline fallback) | Free, offline, no key: quick Rust/C# idiom checks | 3.8 tok/s, no tools, weak at strategy | Fallback when there is no network or key. |

## Division of labour

1. **Design** — OpenHands writes the problem in the format
   `[OBJETIVO] / [ESTADO ATUAL] / [PROBLEMA] / [HIPÓTESE]` and asks Antigravity.
   Gemini reads the repository when needed and answers with trade-offs.
2. **Decision** — OpenHands decides, records the decision in `docs/adr/`, and
   states explicitly where it diverges from Gemini.
3. **Implementation** — OpenHands writes the smallest coherent change, keeps the
   build green, and adds tests.
4. **Review** — for non-trivial diffs, OpenHands sends the changed files to GLM
   (or Qwen offline) with a concrete checklist (ownership, FFI safety, error
   handling, idioms). Comments are advisory; OpenHands verifies each claim
   before applying.
5. **Verification** — `cargo fmt --check`, `cargo clippy -D warnings`,
   `cargo test --workspace`, `dotnet test`, plus a real run when the change is
   user-visible.
6. **Commit** — OpenHands commits and pushes to the working branch.

## Headless permissions

`agy -p` cannot answer permission prompts. Reviews therefore attach the files
with `--files` and instruct the agent not to use tools. Repo exploration requires
`permissions.allow` rules in the agy settings; do not use
`--dangerously-skip-permissions` on the shared repository.

## Decision rights

- Scope and product direction: the user.
- Architecture: OpenHands, after Gemini review; divergence is documented.
- Code-level review: GLM first, Qwen when offline, Gemini when the change affects architecture.

## How to consult

```bash
./scripts/ask-antigravity.py --files path/a.rs "..."      # agent with repo access
./scripts/ask-gemini.py "pergunta"                        # Gemini API fallback
./scripts/ask-glm.py --files path/a.rs,path/b.cs "..."    # cloud deep review
./scripts/ask-qwen.py --files path/a.rs "..."             # offline fallback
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
