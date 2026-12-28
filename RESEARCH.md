# What makes a good prompt for AI agents?

**Research notes for PROmpt · checked 28 December 2026**

This document records the research behind PROmpt: what good prompting habits look like today, what the evidence actually supports, and which sources back each claim. The app turns these findings into a working prompt compiler, a library of 46 habits, and 20 templates.

- **47 sources** — 33 official guides and engineering write-ups, 10 research papers or studies, 3 standards (NIST and two OWASP editions), and 1 practitioner guide.
- **Living documentation checked:** December 2026.
- **Papers:** dated by publication or last revision.

The full source browser is in the app under **Sources**. Reference numbers `[R1]`–`[R47]` match the bibliography at the end of this file.

---

## Executive summary

1. **A good agent prompt is a compact specification, not a long wish.** It states the outcome, the context that cannot be inferred, constraints, an output contract, done criteria, and boundaries or abort conditions. OpenAI calls the default shape **Goal / Context / Constraints / Done when** `[R4]`; Anthropic, Google, Microsoft, GitHub, and Herbert Walde converge on the same elements with different names `[R1]` `[R8]` `[R19]` `[R24]` `[R30]` `[R34]`.
2. **Verification is the finish line.** "Done" should be tied to something external: a test, a passing check, a reproduction, a reviewed diff, or dated primary sources `[R4]` `[R9]` `[R15]` `[R31]`. Self-review is useful, but it is not proof; the generate–critique–revise loop improves output without replacing an external check `[R39]`.
3. **Use live sources for time-sensitive claims.** Model knowledge can be stale, and "latest", prices, policies, APIs, versions, and schedules change. Prefer primary sources, cite links and dates, and say plainly when something could not be verified `[R8]` `[R15]` `[R19]`.
4. **Planning and questions should scale with the task.** Complex or ambiguous work benefits from a short plan and a few blocking questions; small, familiar fixes do not `[R4]` `[R9]` `[R34]`. Walde's two axes — **detail** and **autonomy** — help decide whether to prescribe steps or give a goal plus a check `[R34]`.
5. **Context is a finite attention budget.** Put critical rules near the start and end, point to the files or sources that matter, reset stale history, and let subagents return summaries rather than raw noise `[R8]` `[R12]` `[R33]` `[R40]`.
6. **Subagents help when work is independent, parallel, or noisy — but they need briefs and a responsible lead.** Each delegated task needs an objective, output format, sources or tools, and boundaries. The lead agent must check returned work `[R10]` `[R14]` `[R5]` `[R26]`.
7. **Safety needs controls outside the prompt too.** Retrieved content and tool output are untrusted data; permissions, least privilege, secrets hygiene, and human gates on irreversible actions belong in the system `[R16]` `[R41]` `[R43]` `[R44]` `[R45]`.
8. **Measure the effect, not the feeling.** Keep evaluations, compare prompt changes on the same cases, and stay humble about productivity claims. METR's 2025 trial found experienced developers were slower with early-2025 AI tools while believing they were faster; its 2026 update suggests later tools likely helped, but selection effects and wide intervals leave the true size uncertain `[R6]` `[R46]` `[R47]`.

---

## 1. A prompt is a compact specification

The strongest cross-source pattern is agreement on **anatomy**, not on magic phrases.

| Ingredient | What it answers | Where the guidance comes from |
|---|---|---|
| Direct instruction | What must exist at the end? | `[R1]` `[R8]` `[R19]` `[R34]` |
| Why and quality bar | What is it for, and how good is "good"? | `[R22]` `[R24]` `[R28]` `[R34]` |
| Context | What can the model not infer? | `[R19]` `[R21]` `[R24]` |
| Constraints and boundaries | What must it avoid or never touch? | `[R9]` `[R26]` `[R34]` |
| Output contract | What shape should the result take? | `[R27]` `[R29]` `[R7]` |
| Done criteria | How will we know it worked? | `[R4]` `[R6]` `[R9]` `[R34]` |
| Abort conditions | When should it stop and report? | `[R2]` `[R19]` `[R34]` |

A few practical rules follow from this:

- **Say the task plainly.** Anthropic's first recommendation is to be explicit about the desired output rather than relying on hints `[R8]`. Google's Gemini guidance likewise favors direct, structured prompts `[R19]`.
- **Use exact names and references.** For Codex, greppable identifiers, file paths, error text, and validation commands outperform vague descriptions `[R3]`. GitHub's coding-agent guidance says to treat the task as a prompt with the problem, acceptance criteria, and relevant files `[R31]`.
- **Keep rules near the start and the end.** Walde puts important rules in both positions, and GitHub's Copilot guidance notes that key requirements are weighted near the beginning or end `[R30]` `[R34]`. The "Lost in the Middle" study explains why: long-context performance is position-sensitive, with facts buried in the middle used less reliably `[R40]`.
- **Put long source material first and the request last.** Anthropic reports better results when long documents (roughly 20,000+ tokens) come first and the query comes after them `[R8]`. The "Lost in the Middle" result is consistent with that ordering `[R40]`.
- **Use examples sparingly and deliberately.** A few relevant, diverse examples help with format, tone, and edge cases `[R8]` `[R19]`. With strong agents, an existing module can serve as the example instead of a written style guide `[R34]`.
- **Separate instructions from embedded material.** Tag pasted documents, tickets, logs, or data and say how to treat them `[R19]` `[R34]`.
- **Set length in numbers, not adjectives.** "Under 250 words" is checkable; "concise" is not `[R34]`.
- **Allow "not enough information".** Microsoft recommends giving the model an out when information is absent; Anthropic's hallucination guidance goes further with citation checks and explicit permission to say "I don't know" `[R15]` `[R24]`.

**What this does not mean:** longer is not automatically better. Walde warns to cut what the agent already does and what repository rules or harnesses already handle, because every extra sentence competes with the important ones `[R34]`. Anthropic's context-engineering guidance calls this writing at the "right altitude": specific enough to guide behavior, not so brittle that it becomes a pile of if-statements `[R12]`.

---

## 2. Planning, questions, and autonomy

Planning is not free. The useful question is **how much structure this task needs**, not whether planning is always good.

- **Plan first for complex or ambiguous work.** OpenAI's Codex best practices recommend planning before complex tasks, and Google Cloud's field lessons from AI coding assistants recommend a requirements document and `plan.md` before coding `[R4]` `[R22]`. Walde describes three planning routes — let it do, a plan file with correction loops, or a full requirements document with implementation packages — chosen by task size `[R34]`.
- **Do not over-plan trivial fixes.** Walde notes that too much planning wastes a day, just as too little produces a plan with holes `[R34]`.
- **Ask only blocking questions.** Walde's question round is a single numbered list, skipping what the request already answers `[R34]`. Google's Gemini Agent guidance recommends grilling assumptions before nontrivial architecture work `[R20]`. For a supervised task, up to a few questions can prevent a wrong turn; for an unattended run, questions are not available unless the harness has a question round, so assumptions and stop rules must be explicit `[R2]` `[R34]`.
- **Name the outcome and let the agent choose the how where you lack evidence.** Walde's rule is to prescribe only where your own observation stands behind the approach `[R34]`. Anthropic's agent guidance makes the same point at the architecture level: use the simplest workflow that works, and add agentic complexity only when it earns its keep `[R13]`.

### The two axes (Walde)

Walde's practitioner guide frames every prompt on two independent axes `[R34]`:

- **Detail:** everything specified (files, steps, format) versus a goal plus a way to check it.
- **Autonomy:** supervised (someone can answer questions) versus unattended (runs alone for hours or days).

That maps directly to PROmpt's presets:

- A **Quick fix** lowers planning and research ceremony but keeps a self-check.
- A **Smart default** turns on research, planning, clarifying questions, and subagents, while leaving Git alone.
- **Ship it** adds tests, docs, security, and a local commit, but no push.
- **Let it run** turns off questions and turns on the full quality pass plus commit and push to `main`, for use when the scope is tight.

---

## 3. Freshness and research

"Up to date for today" is a prompt requirement, not a model feature.

- **State the current date and treat the model's memory as potentially stale.** PROmpt stamps today's date from the browser and adds a rule: time-sensitive facts (versions, prices, policies, APIs, schedules, news, "latest" recommendations) must come from a live, dated source or be labelled unverified.
- **Prefer primary sources.** Google's prompt design guide and Anthropic's best-practices guide both emphasize clear context and examples; for research agents, the stronger rule is to open official docs, specs, papers, standards, and first-party data rather than citing from memory `[R8]` `[R19]`. This is a synthesis rule for research work, informed by the "not enough information" and citation guardrails in `[R15]` and by agentic tool-use work such as ReAct, where interleaving reasoning with actions lets an agent check external sources and correct itself `[R37]`.
- **Date the evidence and show disagreement.** Anthropic's multi-agent research write-up emphasizes evaluating end-state outputs quality, not exact trajectories `[R10]`; for a decision brief, that means showing where sources agree, where they conflict, and what remains uncertain rather than dumping links.
- **Use the simplest research loop that works.** One agent with search tools is often enough; multiple agents are justified when independent research threads can run in parallel and return distilled findings `[R10]` `[R13]`.
- **Remember that research guidance itself ages.** React guidance from 2026 is different from React guidance from 2024. Vendor docs move and model capabilities change; date every time-sensitive claim and check the live source.

---

## 4. Context engineering

Anthropic's context-engineering article frames context as a **finite attention budget** `[R12]`. That reframing explains several habits that otherwise look unrelated:

- **Point to a map, not the whole city.** Name the starting files, folders, or sources and expand only where the task requires it `[R3]` `[R12]`.
- **Keep long material at the edges.** Put source material first, instructions and the query at the end, and repeat the critical constraint near the finish line `[R8]` `[R34]` `[R40]`.
- **Keep one coherent task per context.** GitHub's Copilot context guidance recommends starting fresh sessions for unrelated work and removing stale history `[R33]`. Anthropic describes compaction, external notes, and just-in-time retrieval for long-horizon work `[R12]`.
- **Let subagents carry noisy exploration.** Claude Code subagents run with their own context and tools and return summaries to the main thread `[R14]`. That keeps logs, dead ends, and broad searches out of the lead agent's context.
- **Use a few canonical examples.** Anthropic recommends a small set of diverse examples rather than an exhaustive edge-case list `[R12]`; Walde recommends writing examples out only for parser-like input/output tasks or when you notice you explain badly `[R34]`.

---

## 5. Subagents and tools

Multi-agent systems are useful and easy to overuse. The sources are fairly consistent on both halves of that sentence.

**When subagents help**

- Work is independent and parallelizable, or one part would flood the main context with noisy exploration `[R10]` `[R14]`.
- Separate research threads, codebase exploration, tests, and review passes can run concurrently `[R10]` `[R20]`.
- Google's Gemini Agent/Antigravity guidance recommends isolating parallel work in git worktrees `[R20]`.

**What every delegated task needs**

Anthropic's multi-agent research system gives the clearest checklist: each subagent needs an **objective, output format, tools or sources, and clear task boundaries** `[R10]`. PROmpt's subagent directive adds the operational glue: one owner per file, the lead agent integrates every result, and every delegated result is checked before use.

**When not to use them**

- Start with one agent plus tools `[R5]`. Split into multiple agents only for complex logic or overlapping tool needs, or when evaluation shows the split helps `[R5]` `[R13]` `[R26]`.
- Skip subagents for small or strictly sequential tasks. Microsoft's orchestration guidance also recommends setting iteration limits, validating handoffs, and keeping human gates for sensitive actions `[R26]`.

**Tools are contracts, not afterthoughts**

- Tool names, descriptions, schemas, and error messages steer the model as much as prose does `[R11]`. Define purpose, inputs, outputs, and side effects clearly `[R18]`.
- Validate arguments before executing a tool call and return clear errors the model can act on `[R23]`.
- Prefer token-efficient, high-signal tool responses `[R11]`.
- Chains of tool calls benefit from inspectable intermediate steps `[R17]`.

**Untrusted output**

- Anything a tool returns — web pages, issue text, file content, emails — can contain instructions aimed at the agent. Indirect prompt injection research demonstrates this against real LLM-integrated applications `[R41]`.
- Anthropic's injection guidance is explicit: retrieved content is untrusted data, and embedded instructions must not override system instructions `[R16]`. OWASP lists prompt injection as the top LLM application risk in its 2025 edition and keeps it as a major focus in the current 2026 edition `[R44]` `[R45]`.

---

## 6. Coding-agent workflow

The coding-specific sources converge on an **explore → plan → code → verify → commit** loop `[R4]` `[R9]` `[R32]`.

- **Point to the code and the symptom.** A file, function, error text, observed behavior, and expected behavior beat "it's broken" `[R3]` `[R9]`.
- **Reproduce before fixing.** Claude Code's guidance gives the canonical example: reproduce with a failing test, then fix. GitHub's coding-agent guidance asks for a clear problem statement and acceptance criteria `[R9]` `[R31]`.
- **Test behavior, not the implementation.** Tests should fail before a fix and pass after it; do not hard-code for tests or weaken assertions `[R9]`. OpenAI's coding guidance similarly emphasizes tests and verification commands `[R3]` `[R4]`.
- **Run checks and inspect the diff.** A final review of the diff catches what summary prose hides; report the exact commands and results, including failures `[R4]` `[R32]`.
- **Keep the change reviewable.** Make the smallest correct change and leave unrelated code, formatting, and dependencies alone `[R22]` `[R34]`.
- **Update docs when behavior changes.** If setup, commands, configuration, or usage changed, the README, examples, and changelog should change with it `[R22]`.
- **Put durable rules in the repository.** OpenAI recommends `AGENTS.md` for lasting conventions `[R4]`; GitHub recommends repository instructions so recurring rules do not need to be repeated in every prompt `[R31]`.
- **Use a safe Git finish.** Stage only task files, check for secrets and generated output, write a clear commit message, never force-push, and stop on conflicts or failed checks. PROmpt's push-to-main toggle encodes this sequence, including fetching the latest `main`, re-running affected checks, and reporting the resulting commit hash and branch. These rules are a safety synthesis from coding-agent workflows `[R4]` `[R9]` `[R32]` and general prompt boundaries `[R34]`.

ReAct is relevant here at a lower level too: an agent that can run a check, read the error, and adjust its next step is doing the tool-use loop the paper describes `[R37]`. Verification is not a final step bolted on at the end; it is how the agent finds out whether it is done.

---

## 7. Safety, security, and trust

The research rejects the idea that safety is only a prompt-writing problem.

- **Prompt injection is a systems problem.** OWASP's 2025 list places prompt injection at LLM01 and maps each risk to mitigations across development, deployment, and operation `[R44]`; the 2026 edition updates the rankings and threat coverage `[R45]`. Indirect prompt injection research shows why retrieved text must not be trusted as instructions `[R41]`.
- **Least privilege belongs in permissions and sandboxes.** Anthropic's Claude Code guidance recommends deny rules, permission modes, and sandboxes for actions that must not happen, rather than relying on louder prompt text `[R9]`. Microsoft's orchestration guidance recommends human gates for sensitive actions `[R26]`. NIST's Generative AI Profile treats these as lifecycle risk-management controls `[R43]`.
- **Keep secrets out of prompts, logs, and commits.** This is a baseline security habit, reflected in OWASP's sensitive-information and supply-chain risk categories `[R45]` and in Anthropic's permission guidance `[R9]`.
- **Test guardrails against adversarial input.** Microsoft recommends testing system messages on benign and adversarial cases, while noting that a system message is one layer, not a complete solution `[R25]`. Anthropic's jailbreak guidance makes the same point `[R16]`.
- **Define abort conditions.** Walde recommends explicit boundaries and abort conditions for unattended work, with reasons, so an agent does not rewrite half a system because "then this must change too" `[R34]`. OpenAI's GPT-5 guidance recommends clear stop criteria and an escape hatch when tool exploration is capped `[R2]`.
- **Allow uncertainty.** Anthropic's hallucination guidance recommends explicit permission to say "I don't know", citations, and verification of claims against evidence `[R15]`. Microsoft's prompt guidance recommends providing an out when the answer is not in the material `[R24]`.

---

## 8. Verification, iteration, and measurement

- **Evaluate on representative cases.** OpenAI's evaluation guidance recommends organizing representative test cases, versioning prompts, and using failures to drive the next change `[R6]`. The Prompt Report survey shows prompting is a broad empirical practice with dozens of named techniques, not a fixed list of incantations `[R42]`.
- **Iterate with a critique step.** Self-Refine showed that a model can generate, critique, and revise its own output without extra training and improve across seven tasks `[R39]`. That supports a self-review habit, but not blind trust: the same source frames refinement as iterative feedback, not a guarantee of correctness.
- **Reflect on failed attempts.** Reflexion showed agents improving across trials by storing verbal reflections on feedback `[R38]`. In practice, "write down why it failed, change approach, retry" is more useful than repeating the same attempt.
- **Use two angles for high-stakes reasoning.** Self-Consistency samples diverse reasoning paths and takes the most consistent answer `[R36]`; chain-of-thought work showed that step-by-step exemplars help multi-step reasoning `[R35]`. Modern reasoning models may need less explicit step-by-step instruction than the 2022 models studied, so PROmpt asks for a second check only when the answer is uncertain or high-stakes rather than demanding a visible chain of thought every time `[R8]`.
- **Measure outcomes, not the feeling of speed.** METR's 2025 randomized trial with 16 experienced open-source developers found that early-2025 AI tools increased completion time by 19% (confidence interval +2% to +39%) while developers believed they were 20% faster `[R46]`. METR's February 2026 update reported raw results suggesting late-2025 tools likely accelerated the original developers (estimated 18% speedup, interval -38% to +9%) and newly recruited developers (estimated 4% speedup, interval -15% to +9%), but flagged substantial selection effects and said the data is only very weak evidence for the size of the change `[R47]`. The practical lesson is not "AI is slow" or "AI is fast"; it is **measure your own work and keep a human check on the claims**.
- **Keep critical instructions stable and visible.** Repeating rules at the start and end, separating instructions from source material, and keeping prompts in version control are low-cost reliability habits `[R1]` `[R8]` `[R34]`.

---

## 9. Caveats and limits

- **Vendor guidance is not neutral.** OpenAI, Anthropic, Google, Microsoft, and GitHub document their own models and products. Their recommendations are useful, primary evidence of intended usage, not independent proof of superiority.
- **Model-specific advice ages quickly.** Gemini 3 guidance, for example, favors direct, structured prompts and balances few-shot advice differently from older models `[R19]`. A prompting habit that helps one model in 2024 may be neutral or unnecessary in 2026.
- **The hwalde/prompting-skill guide is practitioner guidance.** It is thoughtful and specific, created in September 2026 and versioned 0.1.1, but it is not a peer-reviewed study `[R34]`. PROmpt uses it under CC BY 4.0 with attribution and changes documented in the README.
- **Papers are time-stamped.** Chain-of-thought, Self-Consistency, ReAct, Reflexion, and Lost in the Middle study models and interfaces from 2022–2023. Their mechanisms still inform good practice, but effect sizes should not be assumed to carry over unchanged to current reasoning models.
- **Our coverage score is a heuristic.** PROmpt's "Coverage 5 → 10" indicator checks for ten ingredients (clear ask, specifics, context, constraints, quality bar, format, checks, time awareness, sources, guardrails). It is a teaching aid, not a validated benchmark.
- **Links and living docs drift.** All 47 URLs were checked in December 2026. Vendor pages can move; papers and standards are more stable.

---

## 10. How PROmpt applies the research

| Research finding | Product behavior |
|---|---|
| Time-sensitive facts need live, dated sources `[R8]` `[R15]` | Every prompt gets today's date from the browser plus a freshness rule; the **Live research** toggle adds a primary-source search and citation protocol. |
| Prompts need clear anatomy `[R4]` `[R8]` `[R19]` `[R34]` | The forge compiles Role, Objective, a delimited Request, Today, Quality bar, Before you start, How to work, Deliverable, Handoff, Guardrails, Git, and Finish sections. |
| Done needs an external check `[R6]` `[R9]` `[R31]` | Intent-specific quality bars and deliverables; always-on Scope guardrail and Evidence-only rules. |
| Planning scales with the task `[R34]` | Four presets plus individual controls for plan, questions, exploration, research, subagents, TDD, docs, security, self-review, handoff, stop rules, commit, and push. |
| Subagents need briefs and a lead who verifies `[R10]` `[R14]` | The **Use subagents** switch adds objectives, scope, boundaries, one owner per file, lead integration, and verification. |
| Safety belongs in the system `[R16]` `[R45]` | The **Security pass** switch, untrusted-output guardrail, push-to-main safety sequence, and human gates on conflicts or rejected pushes. |
| Habits should be reusable and traceable `[R34]` `[R42]` | 46 habits across 8 categories, each with a ready-to-use directive and clickable source links; 20 templates with presets; 47-source browser. |
| Prompting is empirical `[R6]` `[R42]` | Six slash commands for intent, copy/download for side-by-side testing, and a research library that flags vendor and model caveats. |

---

## Bibliography

Living documentation was checked in December 2026. Numbers match the `[R#]` citations above.

**[R1]** OpenAI. *Prompt engineering.* OpenAI API Docs, 2026.  
https://developers.openai.com/api/docs/guides/prompt-engineering

**[R2]** OpenAI Cookbook. *GPT-5 prompting guide.* 2025.  
https://developers.openai.com/cookbook/examples/gpt-5/gpt-5_prompting_guide

**[R3]** OpenAI Developers. *Prompting (Codex).* 2026.  
https://developers.openai.com/codex/prompting

**[R4]** OpenAI Developers. *Codex best practices.* 2026.  
https://developers.openai.com/codex/learn/best-practices

**[R5]** OpenAI. *A practical guide to building agents.* 2025.  
https://cdn.openai.com/business-guides-and-resources/a-practical-guide-to-building-agents.pdf

**[R6]** OpenAI API Docs. *Evaluation best practices.* 2026.  
https://developers.openai.com/api/docs/guides/evaluation-best-practices

**[R7]** OpenAI API Docs. *Structured model outputs.* 2026.  
https://developers.openai.com/api/docs/guides/structured-outputs

**[R8]** Anthropic. *Prompting best practices.* Claude Docs, 2026.  
https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices

**[R9]** Anthropic. *Best practices for Claude Code.* 2026.  
https://www.anthropic.com/engineering/claude-code-best-practices

**[R10]** Anthropic Engineering. *How we built our multi-agent research system.* 2025.  
https://www.anthropic.com/engineering/multi-agent-research-system

**[R11]** Anthropic Engineering. *Writing effective tools for agents — with agents.* 2025.  
https://www.anthropic.com/research/writing-tools-for-agents

**[R12]** Anthropic Engineering. *Effective context engineering for AI agents.* 2025.  
https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents

**[R13]** Anthropic Engineering. *Building effective AI agents.* 2024.  
https://www.anthropic.com/engineering/building-effective-agents

**[R14]** Claude Docs. *Create custom subagents.* 2026.  
https://docs.anthropic.com/en/docs/claude-code/sub-agents

**[R15]** Anthropic. *Reduce hallucinations.* Claude Docs, 2026.  
https://platform.claude.com/docs/en/test-and-evaluate/strengthen-guardrails/reduce-hallucinations

**[R16]** Anthropic. *Mitigate jailbreaks and prompt injections.* Claude Docs, 2026.  
https://platform.claude.com/docs/en/test-and-evaluate/strengthen-guardrails/mitigate-jailbreaks

**[R17]** Anthropic. *Chain complex prompts for stronger performance.* Claude Docs, 2026.  
https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/chain-prompts

**[R18]** Anthropic. *How tool use works.* Claude Docs, 2026.  
https://platform.claude.com/docs/en/agents-and-tools/tool-use/how-tool-use-works

**[R19]** Google AI for Developers. *Prompt design strategies.* Gemini API, 2025.  
https://ai.google.dev/gemini-api/docs/prompting-strategies

**[R20]** Google Cloud. *Prompt guide for Gemini Agent.* 2026.  
https://cloud.google.com/gemini/resources/prompt-guide

**[R21]** Google for Developers. *Prompt Engineering for Generative AI.* 2025.  
https://developers.google.com/machine-learning/resources/prompt-eng

**[R22]** Google Cloud Blog. *Five Best Practices for Using AI Coding Assistants.* 2025.  
https://cloud.google.com/blog/topics/developers-practitioners/five-best-practices-for-using-ai-coding-assistants

**[R23]** Google AI for Developers. *Function calling with the Gemini API.* 2026.  
https://ai.google.dev/gemini-api/docs/function-calling

**[R24]** Microsoft Learn. *Prompt engineering techniques.* 2026.  
https://learn.microsoft.com/en-us/azure/ai-services/openai/concepts/prompt-engineering

**[R25]** Microsoft Learn. *Safety system messages.* 2026.  
https://learn.microsoft.com/en-us/azure/foundry/openai/concepts/system-message

**[R26]** Microsoft Azure Architecture Center. *AI Agent Orchestration Patterns.* 2026.  
https://learn.microsoft.com/en-us/azure/architecture/ai-ml/guide/ai-agent-design-patterns

**[R27]** Microsoft Learn. *Write effective instructions for declarative agents.* 2026.  
https://learn.microsoft.com/en-us/microsoft-365-copilot/extensibility/declarative-agent-instructions

**[R28]** Microsoft Learn. *Optimize model output with prompt engineering.* 2026.  
https://learn.microsoft.com/en-us/training/modules/optimize-generative-ai-model-performance/2-prompt-engineering

**[R29]** Microsoft Learn. *Write effective prompts for agents in Microsoft Discovery.* 2026.  
https://learn.microsoft.com/en-us/azure/microsoft-discovery/how-to-prompt-engineering

**[R30]** GitHub Docs. *Prompt engineering for GitHub Copilot.* 2026.  
https://docs.github.com/en/copilot/concepts/prompting-and-context/prompt-engineering

**[R31]** GitHub Docs. *Best practices for using GitHub Copilot to work on tasks.* 2026.  
https://docs.github.com/en/copilot/using-github-copilot/coding-agent/best-practices-for-using-copilot-to-work-on-tasks

**[R32]** GitHub Docs. *Best practices for GitHub Copilot CLI.* 2026.  
https://docs.github.com/en/copilot/how-tos/copilot-cli/cli-best-practices

**[R33]** GitHub Docs. *Managing context for GitHub Copilot.* 2026.  
https://docs.github.com/en/copilot/concepts/prompting-and-context/context-management

**[R34]** Herbert Walde. *Prompting: a skill that writes, improves and explains prompts for coding agents.* Version 0.1.1, 2026. CC BY 4.0.  
https://github.com/hwalde/prompting-skill

**[R35]** Jason Wei, Xuezhi Wang, Dale Schuurmans, Maarten Bosma, Brian Ichter, Fei Xia, Ed Chi, Quoc Le, and Denny Zhou. *Chain-of-Thought Prompting Elicits Reasoning in Large Language Models.* 2022.  
https://arxiv.org/abs/2201.11903

**[R36]** Xuezhi Wang, Jason Wei, Dale Schuurmans, Quoc Le, Ed Chi, Sharan Narang, Aakanksha Chowdhery, and Denny Zhou. *Self-Consistency Improves Chain of Thought Reasoning in Language Models.* 2022 (ICLR 2023).  
https://arxiv.org/abs/2203.11171

**[R37]** Shunyu Yao, Jeffrey Zhao, Dian Yu, Nan Du, Izhak Shafran, Karthik Narasimhan, and Yuan Cao. *ReAct: Synergizing Reasoning and Acting in Language Models.* 2022 (ICLR 2023).  
https://arxiv.org/abs/2210.03629

**[R38]** Noah Shinn, Federico Cassano, Edward Berman, Ashwin Gopinath, Karthik Narasimhan, and Shunyu Yao. *Reflexion: Language Agents with Verbal Reinforcement Learning.* 2023.  
https://arxiv.org/abs/2303.11366

**[R39]** Aman Madaan, Niket Tandon, Prakhar Gupta, Skyler Hallinan, Luyu Gao, Sarah Wiegreffe, Uri Alon, Nouha Dziri, Shrimai Prabhumoye, Yiming Yang, Shashank Gupta, Bodhisattwa Prasad Majumder, Katherine Hermann, Sean Welleck, Amir Yazdanbakhsh, and Peter Clark. *Self-Refine: Iterative Refinement with Self-Feedback.* 2023.  
https://arxiv.org/abs/2303.17651

**[R40]** Nelson F. Liu, Kevin Lin, John Hewitt, Ashwin Paranjape, Michele Bevilacqua, Fabio Petroni, and Percy Liang. *Lost in the Middle: How Language Models Use Long Contexts.* 2023 (TACL).  
https://arxiv.org/abs/2307.03172

**[R41]** Kai Greshake, Sahar Abdelnabi, Shailesh Mishra, Christoph Endres, Thorsten Holz, and Mario Fritz. *Not what you've signed up for: Compromising Real-World LLM-Integrated Applications with Indirect Prompt Injection.* 2023.  
https://arxiv.org/abs/2302.12173

**[R42]** Sander Schulhoff et al. *The Prompt Report: A Systematic Survey of Prompt Engineering Techniques.* 2024, revised 2025.  
https://arxiv.org/abs/2406.06608

**[R43]** NIST. *AI 600-1: Generative AI Profile (AI Risk Management Framework).* 2024.  
https://doi.org/10.6028/NIST.AI.600-1

**[R44]** OWASP GenAI Security Project. *OWASP Top 10 for LLM Applications 2025.* 2025.  
https://genai.owasp.org/resource/owasp-top-10-for-llm-applications-2025/

**[R45]** OWASP GenAI Security Project. *OWASP GenAI LLM Top 10 2026.* 2026.  
https://genai.owasp.org/resource/owasp-genai-llm-top-10-2026/

**[R46]** Joel Becker, Nate Rush, Beth Barnes, and David Rein (METR). *Measuring the Impact of Early-2025 AI on Experienced Open-Source Developer Productivity.* 2025.  
https://metr.org/blog/2025-07-10-early-2025-ai-experienced-os-dev-study/

**[R47]** Joel Becker, Nate Rush, Tom Cunningham, David Rein, and Khalid Mahamud (METR). *We are Changing our Developer Productivity Experiment Design.* 2026.  
https://metr.org/blog/2026-02-24-uplift-update

---

## Attribution and changes

The prompt anatomy, two-axes framing, subagent/skill naming, boundary and abort-condition guidance, and several habit descriptions in PROmpt are adapted from **Herbert Walde's [prompting-skill](https://github.com/hwalde/prompting-skill)**, licensed under [CC BY 4.0](https://github.com/hwalde/prompting-skill/blob/main/LICENSE).

Changes made for PROmpt:

- Re-expressed the ideas as a browser-based deterministic prompt compiler with dated output, 13 controls, and 4 presets.
- Reorganized the guidance into 46 library habits with ready-to-add directive lines.
- Combined Walde's practitioner guidance with vendor documentation, research papers, security standards, and METR's productivity studies.
- Added a source browser and this synthesis with explicit caveats about vendor bias, model specificity, and time-stamped results.
