# PROmpt

**Rough asks in. Precision briefs out.**

PROmpt is a browser-based prompt workshop. Paste the prompt you would actually type, switch on what you want the AI to do, and copy a dated, research-backed brief that is ready to run. It needs no account and no API key, and your prompts stay in your browser. The interface uses a soft, neumorphic style based on the widget studies of Ibrahim Asiri: charcoal trays, tactile switches, rounded wells, and a burnt-orange accent.

## What it does

- **Turns a rough prompt into a structured brief** — role, objective, a delimited request, today's date, a quality bar, working rules, deliverable, handoff, guardrails, optional Git steps, and a finish line.
- **Stamps the prompt with today's date** from the browser and adds a freshness rule for time-sensitive facts.
- **Detects the kind of task** — product build, bug fix, refactor, research brief, review, writing/planning, data analysis, or general — and applies a matching role, quality bar, and output contract.
- **Lets you switch 13 agent behaviors on and off** — live research, plan first, ask if blocked, read first, subagents, test-first (TDD), update docs, security pass, self-review, handoff report, stop rules, local commit, and push to main.
- **Keeps three controls always on** — today's date and freshness, scope guardrail, and evidence-only reporting.
- **Offers four presets** — Smart default, Quick fix, Ship it, and Let it run.
- **Supports slash commands** in the raw prompt: `/research`, `/fix`, `/build`, `/review`, `/write`, `/analyze`, and `/refactor`.
- **Ships a Mega Library** — 46 prompting habits across 8 categories (each with a ready-to-add directive and source links) plus 20 templates that load into the forge with a preset.
- **Ships a source browser** — 47 primary and authoritative sources, with a seven-point synthesis of what they agree on.
- **Works locally** — raw prompt, toggles, and library directives persist in `localStorage`. No server, no tracking, no prompt leaves the page.
- **Also runs as a coding-agent skill** — the same compiler is bundled for Node, so an agent can forge a prompt in the chat.

## Run it

Requirements: Node.js 20+ and npm.

```bash
npm install
npm run dev
```

Open the URL that Vite prints (default: `http://localhost:3000`).

```bash
npm test           # 30 tests for the compiler, toggles, presets, and library integrity
npm run build      # type-check and build to dist/
npm run preview    # serve the production build
npm run skill:build # rebuild the bundled skill compiler from src/
```

## Use PROmpt as a skill

The folder `skills/prompt/` is an agent skill for Claude Code, Cursor, GitHub Copilot, opencode, Junie, and other agents that read `SKILL.md` files. It runs the same compiler as the app, bundled into one Node file with no install step. You need Node.js 20 or newer.

Copy the skill into the folder your agent reads:

```bash
# Claude Code
git clone https://github.com/thijnperd/PROmpt.git /tmp/prompt-forge
cp -r /tmp/prompt-forge/skills/prompt ~/.claude/skills/prompt

# Cursor, GitHub Copilot, opencode, Junie
cp -r /tmp/prompt-forge/skills/prompt ~/.agents/skills/prompt
```

Then ask your agent to use the `prompt` skill, for example: _"Use the prompt skill to turn this into a brief: make the checkout faster on phones, use subagents, push to main."_

The agent reads the rough ask as written, picks a preset (`default`, `quick`, `ship`, `autopilot`) and any switches the user names, then runs `node scripts/forge.mjs` and prints the compiled brief in the chat. Nothing leaves the machine, and no model call is made by the compiler.

You can also run the compiler yourself:

```bash
node skills/prompt/scripts/forge.mjs --prompt "make the checkout faster on phones" --preset ship --toggle push=on
node skills/prompt/scripts/forge.mjs --json <<'EOF'
{ "prompt": "/research best prompting habits right now", "habits": ["direct-instruction"] }
EOF
node skills/prompt/scripts/forge.mjs --list habits
```

Options: `--prompt`, `--file`, `--preset`, `--toggle <id=on|off>`, `--habit <id>`, `--add "<line>"`, `--date YYYY-MM-DD`, `--json`, `--list [section]`, `--help`. Piped text or a JSON object on stdin works too. Without `--date`, the script stamps today's local date. `skills/prompt/SKILL.md` documents the agent workflow; edit `skills/prompt/scripts/cli.ts` and run `npm run skill:build` to change and rebuild the bundle.

## How the prompt engine works

The compiler lives in `src/lib/forge.ts` and is deterministic. It does not call an LLM.

1. **Parse the input.** A recognized slash command sets the intent and strips the command. `/research` also forces the live-research rules on, even if the Live research switch is off. A bare slash command returns a clear inline message.
2. **Detect the intent.** Weighted keyword signals pick one of eight task lenses. Unknown asks fall back to a general expert brief.
3. **Compose sections.** The request goes inside `<request>` tags so its role is explicit. Every prompt gets today's long date, a freshness rule, an intent-specific quality bar, a deliverable format, scope/truth/untrusted-content guardrails, and a final finish line. Toggles add sections and rules; commit adds a local-only Git section; push to main implies commit and adds fetch, verify, commit, push, and stop-on-conflict rules.
4. **Report coverage.** A ten-point heuristic scores the raw prompt and the forged prompt (clear ask, specifics, context, constraints, quality bar, output format, checks, time awareness, sources, guardrails). It is a teaching aid, not a benchmark.
5. **Copy or download.** Copy writes the plain prompt to the clipboard. Download saves `prompt-YYYY-MM-DD.md`.

### Controls and dependencies

| Control | Default | What it adds |
|---|---|---|
| Live research | On | Search current primary sources, date claims, link evidence, separate fact from inference |
| Plan first | On | Short plan with steps, risks, and verification before starting |
| Ask if blocked | On | Up to 3 questions only when a wrong assumption would change the outcome |
| Read first | On | Inspect the workspace, docs, data, or examples and reuse existing patterns |
| Use subagents | On | Parallel independent work, clear briefs, one owner per file, lead verifies |
| Test-first (TDD) | Off | Failing test first, then the minimum code, never weaken tests |
| Update docs | Off | Refresh README, examples, changelog, and comments made stale |
| Security pass | Off | Check secrets, input handling, auth, injection, and dependencies |
| Self-review loop | On | Re-read the request, review the work, fix gaps, re-run checks |
| Handoff report | On | Delivered / Evidence / Open items (adapted per intent) |
| Stop rules | On | Bounded retries; change approach or report a blocker after two failed attempts |
| Commit locally | Off | Stage only task files, write a clear commit, do not push |
| Push to main | Off | Fetch, integrate, verify, commit, push to `main`; never force-push; stop on conflicts |

`Push to main` automatically turns `Commit locally` on and locks it until push is turned off. Turning commit off also turns push off.

### Slash commands

| Command | Intent | Example |
|---|---|---|
| `/research` | Research brief | `/research the best prompting habits for coding agents right now` |
| `/fix` | Bug fix | `/fix the login spinner on Safari` |
| `/build` | Product build | `/build a bakery landing page` |
| `/review` | Review | `/review the checkout changes on this branch` |
| `/write` | Writing & planning | `/write a launch email for our coffee` |
| `/analyze` | Data analysis | `/analyze sales.csv by region` |
| `/refactor` | Refactor | `/refactor the billing module` |

## Mega Library

The library data lives in `src/data/`:

- `habits.ts` — 46 habits in 8 categories: Foundations, Context, Structure, Reasoning, Agents & tools, Coding workflow, Safety & trust, and Iteration. Each habit has a summary, when to use it, a directive line, and 1–3 source links. "Add to prompt" appends the directive to the forged prompt's **How to work** section.
- `templates.ts` — 20 templates across Build, Fix, Review, Research, Write, Plan, and Data. "Use template" loads the rough prompt, applies its preset, clears extra library directives, and returns to the forge.
- `sources.ts` — 47 sources with organization, year, category, link, summary, and key takeaway.
- `toggles.ts` — 13 control definitions, 3 groups, 4 presets, and the commit/push dependency rules.

## Research

The full synthesis, caveats, and numbered bibliography are in [RESEARCH.md](RESEARCH.md).

Research counts at a glance:

- **47 sources** — official docs and engineering guides from OpenAI, Anthropic, Google, Microsoft, and GitHub; Herbert Walde's prompting skill; 10 papers/studies; NIST AI 600-1; OWASP LLM Top 10 2025 and 2026.
- **7 agreed findings** — a prompt is a spec; verification is the finish line; plan in proportion; context is a budget; subagents need briefs and a responsible lead; safety needs system controls; measure outcomes, not the feeling.
- **Living documentation checked:** December 2026.
- **Caveats:** vendor guidance is model-specific and not neutral; papers are time-stamped; Walde's skill is practitioner guidance; the coverage score is a heuristic.

PROmpt's research was synthesized from primary sources, with summaries and takeaways written for this project. No source text is reproduced beyond short attributed phrases.

## Project structure

```text
.
├── index.html
├── public/favicon.svg
├── src/
│   ├── App.tsx                 # hash views, persisted state, handlers
│   ├── main.tsx
│   ├── styles.css              # design system + responsive layout
│   ├── types.ts
│   ├── components/
│   │   ├── Header.tsx
│   │   ├── Footer.tsx
│   │   ├── Forge.tsx           # hero, raw input, forged output, mobile dock
│   │   ├── TogglePanel.tsx     # presets, 13 controls, always-on floor
│   │   ├── Library.tsx         # habits + templates browser
│   │   └── Sources.tsx         # synthesis + 47-source browser
│   ├── data/
│   │   ├── habits.ts
│   │   ├── templates.ts
│   │   ├── sources.ts
│   │   ├── toggles.ts
│   │   ├── samples.ts
│   │   └── links.ts
│   └── lib/
│       ├── forge.ts            # compiler, intent detection, scoring, date helpers
│       ├── forge.test.ts       # 30 Vitest tests
│       ├── slug.ts
│       └── useStoredState.ts
├── skills/
│   └── prompt/
│       ├── SKILL.md            # agent skill instructions
│       └── scripts/
│           ├── cli.ts          # skill CLI source (imports src/lib/forge.ts)
│           └── forge.mjs       # bundled compiler, runnable with Node
├── RESEARCH.md
├── README.md
├── package.json
├── package-lock.json
├── tsconfig.json
└── vite.config.ts
```

## Stack

- React 19 + TypeScript + Vite
- Neumorphic UI based on Ibrahim Asiri's widget studies: charcoal trays, extruded controls, inset wells, orange accent
- Lucide icons
- Self-hosted variable fonts via Fontsource: Manrope (display and body), JetBrains Mono (labels and code)
- Vitest for compiler and data tests

## Credits and license

- Prompt anatomy, the two-axes framing, subagent/skill naming, boundary and abort-condition guidance, and several habit descriptions are adapted from **[prompting-skill](https://github.com/hwalde/prompting-skill) by Herbert Walde**, licensed under [CC BY 4.0](https://github.com/hwalde/prompting-skill/blob/main/LICENSE). Changes: re-expressed as a browser-based deterministic compiler with dated output, 13 controls, and 4 presets; reorganized into 46 library habits; combined with vendor docs, papers, standards, and productivity studies; added the source browser and `RESEARCH.md`.
- Interface design is inspired by the widget studies of **[Ibrahim Asiri](https://dribbble.com/iAsiri)** (Pomodoro widgets, Music widget, Music player widget). No assets were copied; the look was rebuilt in CSS for this app.
- All third-party sources remain the property of their respective authors and are linked, not bundled. See [RESEARCH.md](RESEARCH.md) for the full bibliography and caveats.
- Fonts are distributed under the SIL Open Font License through Fontsource; icons are from Lucide (ISC).
