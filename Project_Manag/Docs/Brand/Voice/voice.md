# Brand: Voice

*This is the main voice file: how this project speaks in everything a person reads (screens, pages, mails, notices, error messages, docs). It holds the rules every text follows. A topic that only some texts need has its own file in this folder and is linked at the end, so open it only when the task calls for it.*

The readers are developers and CI maintainers, often looking at a failed pipeline log in a hurry. They want to know what happened, to which file, and what to do. We sound like a careful colleague: plain, exact and calm, never selling and never apologising.

## Rules for every text

- **Say what happened, where, and what to do.** An error names the path and the fix: "Hardlink restore failed with EXDEV (cache + dist must be same filesystem): cache=... dist=... (fix: ...)".
- **Facts from the code only.** A flag, default or limit is written as the code has it today; when they disagree, the code wins and the text is fixed.
- **Short sentences, active voice, plain words.** "The run stops", not "execution is terminated".
- **No em-dashes.** Use a colon, a comma, a full stop or brackets.
- **Inshallah for real future intent** ("this will inshallah become a flag"), written as the `inshallah` skill says. Never in a statement of how the tool works today.
- **The voice of a Muslim** in the README and the public texts, as the `muslim-voice` skill says: polite, truthful, never boastful.
- **Name a skill, never its path**, and name a sibling repository by its shortcut name.

## Words we choose

| We say | Never | Why |
| --- | --- | --- |
| sidecar (`app.js.br`) | compressed copy, variant | One word for the files the tool writes, used in code and docs alike. |
| cache hit, cache miss | reuse, recalc | The words the log prints. |
| run | job, execution | One call of the binary; a pipeline has steps. |
| fails, stops | crashes, panics | It exits on purpose with a message. |
| Zstandard (`.zst`) in prose, `zstd` in flags | ZSTD, Z-standard | The project's own spelling, and the flag as typed. |

## Topics with their own file

- (None yet. Add `[Short label](topic.md): when to read it` once a topic only some texts need gets its own file.)
