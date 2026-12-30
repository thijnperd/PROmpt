# PROmpt

**Rough asks in. Precision briefs out.**

PROmpt is a local-first prompt compiler that runs as a desktop app. Paste the prompt you would actually type, switch on what you want the AI to do, and copy a dated, research-backed brief that is ready to run. It needs no account and no API key. The app is written in Rust with an egui/OpenGL interface, and it ships in four complete styles: Neumorphism, Y2K Futurism, McBling & DIY Social Web, and Frutiger Aero & Web 2.0.

## Screenshots

All screenshots are 1440 × 920 captures of the app in each of its four styles. The repository folder is `screenshots/`.

### Neumorphism

| Forge | Mega Library |
|---|---|
| ![Forge in Neumorphism](screenshots/neu-forge.png) | ![Mega Library in Neumorphism](screenshots/neu-library.png) |
| **Sources** | **Settings** |
| ![Sources in Neumorphism](screenshots/neu-sources.png) | ![Settings in Neumorphism](screenshots/neu-settings.png) |

### Y2K Futurism

| Forge | Mega Library |
|---|---|
| ![Forge in Y2K Futurism](screenshots/y2k-forge.png) | ![Mega Library in Y2K Futurism](screenshots/y2k-library.png) |
| **Sources** | **Settings** |
| ![Sources in Y2K Futurism](screenshots/y2k-sources.png) | ![Settings in Y2K Futurism](screenshots/y2k-settings.png) |

### McBling & DIY Social Web

| Forge | Mega Library |
|---|---|
| ![Forge in McBling](screenshots/mcbling-forge.png) | ![Mega Library in McBling](screenshots/mcbling-library.png) |
| **Sources** | **Settings** |
| ![Sources in McBling](screenshots/mcbling-sources.png) | ![Settings in McBling](screenshots/mcbling-settings.png) |

### Frutiger Aero & Web 2.0

| Forge | Mega Library |
|---|---|
| ![Forge in Frutiger Aero](screenshots/aero-forge.png) | ![Mega Library in Frutiger Aero](screenshots/aero-library.png) |
| **Sources** | **Settings** |
| ![Sources in Frutiger Aero](screenshots/aero-sources.png) | ![Settings in Frutiger Aero](screenshots/aero-settings.png) |

## Download and run

- **Windows (portable):** run `release/PROmpt.exe`. One file, no installer, no runtime to install. It needs 64-bit Windows 10 or newer with OpenGL.
- **Linux:** `cargo run --release` (needs X11 or Wayland and OpenGL drivers; software rendering works).
- **From source:** install Rust 1.75 or newer, then `cargo build --release`. The binary lands in `target/release/prompt` (or `prompt.exe` on Windows).

```
Usage: prompt [options]

  --style <neu|y2k|mcbling|aero>              Start in a style (default: last used)
  --view <forge|library|sources|settings>     Start on a view
  --size <WxH>                                Window size (default: 1440x920)
  --shot-dir <dir>                            QA mode: save screenshots of every style and view, then exit
  -h, --help                                  Show this help
  -V, --version                               Show the version
```

Settings, presets, toggles, your raw prompt, and the chosen style are saved on this device:
`%APPDATA%\PROmpt\state.json` on Windows, `~/.config/prompt/state.json` on Linux, and `~/Library/Application Support/PROmpt/state.json` on macOS.

## The app

The layout is a real desktop workspace in every style: a sidebar rail with workspace links and a style card, a header with the date and style chip, a main workspace (Forge, Mega Library, Sources), and a status bar. Open **Settings** from the style chip or the style card to switch styles. Changes apply at once and are saved.

- **Forge** — three panes: your rough prompt (with `/command` hints and sample asks), the forged prompt (intent badge, coverage and length pills, sectioned brief, upgrade disclosure, Copy and Save .md), and agent controls (presets, directive tray, 13 toggles, always-on floor). On narrow windows it falls back to two columns.
- **Mega Library** — search, category chips, and cards for 46 habits and 20 templates. "Add to prompt" appends a habit's directive; "Use template" loads a template into the forge.
- **Sources** — seven agreed findings and a searchable library of 47 sources with links.
- **Settings** — four style tiles with live previews, an active badge, and an "Animate surfaces" switch that pauses the animated shaders.

### Styles

| Style | Era | Look |
|---|---|---|
| Neumorphism | 2020s | Soft clay surfaces, extruded trays, inset wells, burnt-orange accent |
| Y2K Futurism | 2000–2003 | Dark gunmetal HUD, brushed-chrome panels, ice blue and acid green, liquid-metal shader backdrop |
| McBling & DIY Social Web | 2003–2007 | Hot pink, glitter, stickers, script display type, black and blood-red dark panes |
| Frutiger Aero & Web 2.0 | 2007–2010 | Wet glass, bubbles, glossy pills, aqua-and-grass world, glass shader backdrop |

Each style has its own palette, fonts (`assets/fonts/`), widgets, icons, hover states, and motion. The Y2K liquid metal and Aero glass backdrops are real GLSL fragment shaders (`src/shader.rs`) drawn behind the panels. Settings → "Animate surfaces" turns the motion off.

The design notes behind each style — where it comes from, its signature traits, its usability traps, and the sources — are in [STYLES.md](STYLES.md).

### Usability rules shared by all styles

- **Focus rings on every control.** Buttons, switches, tabs, chips, presets, toggle rows, nav items, source titles, and style tiles paint their own keyboard focus ring, so Tab always shows where you are.
- **Readable contrast.** Primary buttons on McBling and Aero use the deep accent under the bright gloss, so white labels pass WCAG AA. Muted text stays above 4.5:1 on its surface.
- **Press feedback.** Buttons sink when pressed on Neumorphism, flatten their gloss on Aero, and flash a specular sweep on Y2K hover.
- **Motion respects the switch.** "Animate surfaces" stops the shaders, the McBling sparkle twinkle, and the Y2K sweep.
- **Targets of 24 px or more.** Chips, links, switches, and icon buttons are at least 24 px tall.

### Copy and save

- **Copy** writes the plain brief to the clipboard.
- **Save .md** writes `PROmpt-<date>.md` to your Downloads folder.

## How the prompt engine works

The compiler lives in `src/compiler.rs` and is deterministic. It does not call an LLM.

1. **Parse the input.** A recognized slash command sets the intent and strips the command. `/research` also forces the live-research rules on, even if the Live research switch is off. A bare slash command returns a clear inline message.
2. **Detect the intent.** Weighted keyword signals pick one of eight task lenses. Unknown asks fall back to a general expert brief.
3. **Compose sections.** The request goes inside `<request>` tags so its role is explicit. Every prompt gets today's long date, a freshness rule, an intent-specific quality bar, a deliverable format, scope/truth/untrusted-content guardrails, and a final finish line. Toggles add sections and rules; commit adds a local-only Git section; push to main implies commit and adds fetch, verify, commit, push, and stop-on-conflict rules.
4. **Report coverage.** A ten-point heuristic scores the raw prompt and the forged prompt (clear ask, specifics, context, constraints, quality bar, output format, checks, time awareness, sources, guardrails). It is a teaching aid, not a benchmark.
5. **Copy or save.** Copy writes the plain prompt to the clipboard. Save .md downloads `PROmpt-<date>.md`.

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

Options: `--prompt`, `--file`, `--preset`, `--toggle <id=on|off>`, `--habit <id>`, `--add "<line>"`, `--date YYYY-MM-DD`, `--json`, `--list [section]`, `--help`. Piped text or a JSON object on stdin works too. Without `--date`, the script stamps today's local date. `skills/prompt/SKILL.md` documents the agent workflow.

The skill's TypeScript source lives in `skills/prompt/src/` (compiler, types, and data) with the CLI in `skills/prompt/scripts/cli.ts`. Node is only needed for this tooling:

```bash
npm install
npm test            # Vitest tests for the compiler, presets, and library integrity
npm run skill:build # rebuild skills/prompt/scripts/forge.mjs
```

## Data

All app data ships inside the binary from `assets/data/*.json`:

- `habits.json` — 46 habits in 8 categories: Foundations, Context, Structure, Reasoning, Agents & tools, Coding workflow, Safety & trust, and Iteration. Each habit has a summary, when to use it, a directive line, and 1–3 source links.
- `templates.json` — 20 templates across Build, Fix, Review, Research, Write, Plan, and Data.
- `sources.json` — 47 sources with organization, year, category, link, summary, and key takeaway.
- `synthesis.json` — the seven agreed findings and core sources.
- `toggles.json` — 13 control definitions, 3 groups, 4 presets, and the commit/push dependency rules.
- `samples.json`, `links.json` — sample asks and habit quick links.

The skill sources in `skills/prompt/src/` hold the same library data so the skill stays self-contained.

## Research

The full synthesis, caveats, and numbered bibliography are in [RESEARCH.md](RESEARCH.md).

Research counts at a glance:

- **47 sources** — official docs and engineering guides from OpenAI, Anthropic, Google, Microsoft, and GitHub; Herbert Walde's prompting skill; 10 papers/studies; NIST AI 600-1; OWASP LLM Top 10 2025 and 2026.
- **7 agreed findings** — a prompt is a spec; verification is the finish line; plan in proportion; context is a budget; show the work and hide the thinking; tools are part of the prompt; safety is a prompt requirement.
- **Use it as a checklist, not a guarantee** — the research is directional, and a longer prompt is not automatically better. Measure on your own tasks.

The style research (histories, visual traits, UX pitfalls, and the changes made from it) is in [STYLES.md](STYLES.md).

## Project layout

```
├── Cargo.toml / Cargo.lock
├── release/
│   └── PROmpt.exe              # portable Windows build
├── src/
│   ├── main.rs                 # entry point, CLI options
│   ├── lib.rs
│   ├── app/
│   │   ├── mod.rs              # app state, header, sidebar, status bar, backdrop, QA harness
│   │   ├── forge.rs            # Forge workspace (prompt, output, agent controls)
│   │   ├── library.rs          # Mega Library (habits, templates)
│   │   ├── sources.rs          # Findings and source browser
│   │   └── settings.rs         # Style picker modal
│   ├── compiler.rs             # compiler, intent detection, scoring, date helpers + tests
│   ├── data.rs                 # embedded JSON data
│   ├── theme.rs                # the four style palettes and metadata
│   ├── paint.rs                # custom widget painting for every style
│   ├── icons.rs                # vector icon set
│   ├── shader.rs               # GLSL liquid-metal (Y2K) and glass (Aero) shaders
│   └── fonts.rs                # embedded fonts mapped to roles
├── assets/
│   ├── data/*.json             # library, sources, presets, samples
│   └── fonts/*.ttf             # embedded font files
├── skills/
│   └── prompt/
│       ├── SKILL.md            # agent skill instructions
│       ├── src/                # skill compiler sources + tests
│       └── scripts/
│           ├── cli.ts          # skill CLI source
│           └── forge.mjs       # bundled compiler, runnable with Node
├── RESEARCH.md                 # prompt-engineering research and bibliography
├── STYLES.md                   # style research and UX rules behind the four themes
├── README.md
└── package.json                # tooling for the skill only
```

## Stack

- Rust 2021, `eframe`/`egui` 0.29 with the `glow` OpenGL backend
- Custom-painted widgets (`src/paint.rs`), vector icons (`src/icons.rs`), and GLSL fragment shaders (`src/shader.rs`)
- Embedded fonts: Manrope and JetBrains Mono (Neumorphism), Chakra Petch, Orbitron and Silkscreen (Y2K), Pacifico, Fredoka and Comic Neue (McBling), Nunito Sans (Aero)
- Windows build: `cargo zigbuild --release --target x86_64-pc-windows-gnu` with Zig 0.14 (the result is `release/PROmpt.exe`)
- Vitest for the skill's compiler tests

## Credits and license

- Prompt anatomy, the two-axes framing, subagent/skill naming, boundary and abort-condition guidance, and several habit descriptions are adapted from **[prompting-skill](https://github.com/hwalde/prompting-skill) by Herbert Walde**, licensed under [CC BY 4.0](https://github.com/hwalde/prompting-skill/blob/main/LICENSE). Changes: re-expressed as a local-first deterministic compiler with dated output, 13 controls, and 4 presets; reorganized into 46 library habits; combined with vendor docs, papers, standards, and productivity studies; added the source browser and `RESEARCH.md`.
- The Neumorphism style is inspired by the widget studies of **[Ibrahim Asiri](https://dribbble.com/iAsiri)** (Pomodoro widgets, Music widget, Music player widget). No assets were copied; every style is rebuilt as a custom-painted interface.
- All third-party sources remain the property of their respective authors and are linked, not bundled. See [RESEARCH.md](RESEARCH.md) for the full bibliography and caveats.
- Fonts are distributed under the SIL Open Font License (Pacifico, Fredoka, Comic Neue, Nunito Sans, Manrope, JetBrains Mono, Chakra Petch, Orbitron, Silkscreen).
