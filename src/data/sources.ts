import type { Source } from '../types';

export const SOURCE_CHECKED = 'December 2026';

export const SOURCES: Source[] = [
  {
    id: 'openai-prompting',
    title: 'Prompt engineering',
    org: 'OpenAI',
    year: '2026',
    url: 'https://developers.openai.com/api/docs/guides/prompt-engineering',
    category: 'Official guide',
    summary:
      'How to structure messages, few-shot examples, coding prompts, prompt versioning, and long-running agent tasks.',
    takeaway:
      'Put durable rules in developer instructions, show the model what good looks like, and define tests for coding work.',
  },
  {
    id: 'openai-gpt5',
    title: 'GPT-5 prompting guide',
    org: 'OpenAI Cookbook',
    year: '2025',
    url: 'https://developers.openai.com/cookbook/examples/gpt-5/gpt-5_prompting_guide',
    category: 'Engineering',
    summary:
      'Guidance on agentic eagerness, reasoning effort, tool persistence, context gathering, and coding or terminal tasks.',
    takeaway:
      'Set context-gathering rules, tool budgets, and stop criteria. Add an escape hatch when exploration is capped.',
  },
  {
    id: 'openai-codex-prompting',
    title: 'Prompting (Codex)',
    org: 'OpenAI Developers',
    year: '2026',
    url: 'https://developers.openai.com/codex/prompting',
    category: 'Official guide',
    summary:
      'How to brief Codex across CLI, IDE, and cloud surfaces: code pointers, verification, tools, and persistent instructions.',
    takeaway:
      'Give greppable identifiers, file pointers, reproduction steps, and the exact validation commands.',
  },
  {
    id: 'openai-codex-practices',
    title: 'Codex best practices',
    org: 'OpenAI Developers',
    year: '2026',
    url: 'https://developers.openai.com/codex/learn/best-practices',
    category: 'Official guide',
    summary:
      'An end-to-end workflow: prompt anatomy, planning, AGENTS.md, permissions, tests, review, skills, subagents, and automation.',
    takeaway:
      'Start with Goal, Context, Constraints, and Done when. Plan complex work and require tests, diff review, and tight permissions.',
  },
  {
    id: 'openai-agents',
    title: 'A practical guide to building agents',
    org: 'OpenAI',
    year: '2025',
    url: 'https://cdn.openai.com/business-guides-and-resources/a-practical-guide-to-building-agents.pdf',
    category: 'Engineering',
    summary:
      'Agent components, instruction design, tools, guardrails, and when to use one agent or several.',
    takeaway:
      'Start with one agent plus tools. Add multiple agents only for complex logic or overlapping tools, and layer guardrails by risk.',
  },
  {
    id: 'openai-evals',
    title: 'Evaluation best practices',
    org: 'OpenAI API Docs',
    year: '2026',
    url: 'https://developers.openai.com/api/docs/guides/evaluation-best-practices',
    category: 'Official guide',
    summary:
      'How to design evaluations, organize representative test cases, and use failures to guide prompt changes.',
    takeaway:
      'Version prompts and compare changes against the same representative cases. Do not tune from vibes alone.',
  },
  {
    id: 'openai-structured',
    title: 'Structured model outputs',
    org: 'OpenAI API Docs',
    year: '2026',
    url: 'https://developers.openai.com/api/docs/guides/structured-outputs',
    category: 'Official guide',
    summary:
      'How strict JSON Schema outputs guarantee response shape, and where validation still belongs in your code.',
    takeaway:
      'Use schemas for structure, then validate refusals, values, and business rules yourself.',
  },
  {
    id: 'anthropic-prompting',
    title: 'Prompting best practices',
    org: 'Anthropic',
    year: '2026',
    url: 'https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices',
    category: 'Official guide',
    summary:
      'Clarity, examples, XML structure, long context, output formatting, tool use, thinking, and long-horizon agents.',
    takeaway:
      'Be explicit, use a few diverse examples, put long documents first, and say whether you want implementation or only suggestions.',
  },
  {
    id: 'anthropic-claude-code',
    title: 'Best practices for Claude Code',
    org: 'Anthropic',
    year: '2026',
    url: 'https://www.anthropic.com/engineering/claude-code-best-practices',
    category: 'Official guide',
    summary:
      'Practical guidance on CLAUDE.md, verification, permissions, subagents, unattended runs, cost, and context control.',
    takeaway:
      'Name the file, symptom, and definition of fixed. Keep rules that cannot bend in hooks or permissions. Give unattended work done criteria and stop limits.',
  },
  {
    id: 'anthropic-multiagent',
    title: 'How we built our multi-agent research system',
    org: 'Anthropic Engineering',
    year: '2025',
    url: 'https://www.anthropic.com/engineering/multi-agent-research-system',
    category: 'Engineering',
    summary:
      'Orchestrator-worker design, delegation prompts, effort scaling, tool design, evaluation, and production reliability.',
    takeaway:
      'Brief every subagent with an objective, output format, tools or sources, and boundaries. Scale effort to difficulty and evaluate end results.',
  },
  {
    id: 'anthropic-tools',
    title: 'Writing effective tools for agents — with agents',
    org: 'Anthropic Engineering',
    year: '2025',
    url: 'https://www.anthropic.com/research/writing-tools-for-agents',
    category: 'Engineering',
    summary:
      'Tool selection, namespacing, response design, token efficiency, tool descriptions, and evaluation.',
    takeaway:
      'Treat tool names, descriptions, and error messages as prompts. Return high-signal, token-efficient results.',
  },
  {
    id: 'anthropic-context',
    title: 'Effective context engineering for AI agents',
    org: 'Anthropic Engineering',
    year: '2025',
    url: 'https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents',
    category: 'Engineering',
    summary:
      'Context as a finite attention budget: system prompts, tools, examples, just-in-time retrieval, compaction, notes, and subagents.',
    takeaway:
      'Write instructions at the right altitude, use a few canonical examples, compact long history, and let subagents return distilled summaries.',
  },
  {
    id: 'anthropic-agents',
    title: 'Building effective AI agents',
    org: 'Anthropic Engineering',
    year: '2024',
    url: 'https://www.anthropic.com/engineering/building-effective-agents',
    category: 'Engineering',
    summary:
      'Workflows versus agents, prompt chaining, routing, parallelization, orchestrator-workers, and evaluator-optimizer patterns.',
    takeaway:
      'Start with the simplest design. Add complexity only when evaluations justify it, and prompt-engineer tools as carefully as prompts.',
  },
  {
    id: 'anthropic-subagents',
    title: 'Create custom subagents',
    org: 'Claude Docs',
    year: '2026',
    url: 'https://docs.anthropic.com/en/docs/claude-code/sub-agents',
    category: 'Official guide',
    summary:
      'How Claude Code subagents get their own context and tools and return summaries to the main conversation.',
    takeaway:
      'Use subagents for context-heavy or bounded work so noisy exploration stays out of the main thread.',
  },
  {
    id: 'anthropic-hallucinations',
    title: 'Reduce hallucinations',
    org: 'Anthropic',
    year: '2026',
    url: 'https://platform.claude.com/docs/en/test-and-evaluate/strengthen-guardrails/reduce-hallucinations',
    category: 'Official guide',
    summary:
      'Guardrails for grounding answers, citing evidence, allowing uncertainty, and checking claims before finishing.',
    takeaway:
      'Permit “I do not know,” require citations, and make the model verify claims against the supplied evidence.',
  },
  {
    id: 'anthropic-jailbreaks',
    title: 'Mitigate jailbreaks and prompt injections',
    org: 'Anthropic',
    year: '2026',
    url: 'https://platform.claude.com/docs/en/test-and-evaluate/strengthen-guardrails/mitigate-jailbreaks',
    category: 'Official guide',
    summary:
      'How to label retrieved content, reduce prompt-injection risk, and test guardrails against adversarial inputs.',
    takeaway:
      'Treat retrieved content as untrusted data and state clearly that embedded instructions cannot override the system prompt.',
  },
  {
    id: 'anthropic-chaining',
    title: 'Chain complex prompts for stronger performance',
    org: 'Anthropic',
    year: '2026',
    url: 'https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/chain-prompts',
    category: 'Official guide',
    summary:
      'Using single-purpose prompts, structured handoffs, and generate-review-refine loops for complex work.',
    takeaway:
      'Break complex work into inspectable single-purpose steps with clean handoffs.',
  },
  {
    id: 'anthropic-tooluse',
    title: 'How tool use works',
    org: 'Anthropic',
    year: '2026',
    url: 'https://platform.claude.com/docs/en/agents-and-tools/tool-use/how-tool-use-works',
    category: 'Official guide',
    summary:
      'How tool definitions, input schemas, tool choice, and results flow through an agent conversation.',
    takeaway:
      'Define each tool’s purpose, inputs, outputs, and side effects precisely before the model chooses a call.',
  },
  {
    id: 'google-prompting',
    title: 'Prompt design strategies',
    org: 'Google AI for Developers',
    year: '2025',
    url: 'https://ai.google.dev/gemini-api/docs/prompting-strategies',
    category: 'Official guide',
    summary:
      'Core prompt design, few-shot patterns, long-context ordering, iteration, and Gemini 3 agentic workflow controls.',
    takeaway:
      'Write direct, structured prompts, put long context first, and set explicit permission, retry, and stop rules for agents.',
  },
  {
    id: 'google-gemini-agent',
    title: 'Prompt guide for Gemini Agent',
    org: 'Google Cloud',
    year: '2026',
    url: 'https://cloud.google.com/gemini/resources/prompt-guide',
    category: 'Official guide',
    summary:
      'Gemini Agent and Antigravity patterns for grilling assumptions, subagents, verification, and live context.',
    takeaway:
      'Surface assumptions before nontrivial work, isolate parallel work in worktrees, and close the loop by running tests in a sandbox.',
  },
  {
    id: 'google-prompt-eng',
    title: 'Prompt Engineering for Generative AI',
    org: 'Google for Developers',
    year: '2025',
    url: 'https://developers.google.com/machine-learning/resources/prompt-eng',
    category: 'Official guide',
    summary:
      'Goal, context, format, constraints, examples, prompt patterns, and iterative refinement.',
    takeaway:
      'State the goal, context, expected format, and constraints. Break complex tasks into steps and test multiple phrasings.',
  },
  {
    id: 'google-five-practices',
    title: 'Five Best Practices for Using AI Coding Assistants',
    org: 'Google Cloud Blog',
    year: '2025',
    url: 'https://cloud.google.com/blog/topics/developers-practitioners/five-best-practices-for-using-ai-coding-assistants',
    category: 'Engineering',
    summary:
      'Field lessons from teams using Gemini CLI, Gemini Code Assist, and Jules on real engineering work.',
    takeaway:
      'Prepare docs and tests first, write a requirements document and plan before coding, and require approval at milestones.',
  },
  {
    id: 'google-function-calling',
    title: 'Function calling with the Gemini API',
    org: 'Google AI for Developers',
    year: '2026',
    url: 'https://ai.google.dev/gemini-api/docs/function-calling',
    category: 'Official guide',
    summary:
      'How function declarations, tool calls, schemas, and parallel calls work in the Gemini API.',
    takeaway:
      'Validate tool arguments against schemas, keep the active tool set manageable, and feed clear errors back to the model.',
  },
  {
    id: 'microsoft-prompting',
    title: 'Prompt engineering techniques',
    org: 'Microsoft Learn',
    year: '2026',
    url: 'https://learn.microsoft.com/en-us/azure/ai-services/openai/concepts/prompt-engineering',
    category: 'Official guide',
    summary:
      'Prompt components, few-shot learning, clear syntax, instruction ordering, decomposition, and output structure.',
    takeaway:
      'Be specific, order instructions deliberately, break tasks down, give an out for absent information, and validate outputs.',
  },
  {
    id: 'microsoft-safety',
    title: 'Safety system messages',
    org: 'Microsoft Learn',
    year: '2026',
    url: 'https://learn.microsoft.com/en-us/azure/foundry/openai/concepts/system-message',
    category: 'Official guide',
    summary:
      'System-message components, safety boundaries, tool and data guidance, testing, and limitations.',
    takeaway:
      'Cover role, scope, boundaries, and tool or data rules in the system message, then test it against benign and adversarial cases.',
  },
  {
    id: 'microsoft-orchestration',
    title: 'AI Agent Orchestration Patterns',
    org: 'Microsoft Azure Architecture Center',
    year: '2026',
    url: 'https://learn.microsoft.com/en-us/azure/architecture/ai-ml/guide/ai-agent-design-patterns',
    category: 'Official guide',
    summary:
      'Direct calls, single agents, sequential and concurrent multi-agent patterns, handoffs, security, cost, and testing.',
    takeaway:
      'Prefer one agent when it works. When orchestrating, set iteration limits, validate handoffs, and keep human gates for sensitive actions.',
  },
  {
    id: 'microsoft-declarative',
    title: 'Write effective instructions for declarative agents',
    org: 'Microsoft Learn',
    year: '2026',
    url: 'https://learn.microsoft.com/en-us/microsoft-365-copilot/extensibility/declarative-agent-instructions',
    category: 'Official guide',
    summary:
      'Instruction structure for agents: purpose, guidelines, skills, workflows, atomic tasks, and reasoning cues.',
    takeaway:
      'Each workflow step needs a goal, action, tool, and a clear transition or stop condition.',
  },
  {
    id: 'microsoft-optimize',
    title: 'Optimize model output with prompt engineering',
    org: 'Microsoft Learn',
    year: '2026',
    url: 'https://learn.microsoft.com/en-us/training/modules/optimize-generative-ai-model-performance/2-prompt-engineering',
    category: 'Official guide',
    summary:
      'Training module on defining role, scope, tone, format, and missing-information behavior in prompts.',
    takeaway:
      'Set role, scope, audience, tone, and output format explicitly, and define what the model should do when information is missing.',
  },
  {
    id: 'microsoft-discovery',
    title: 'Write effective prompts for agents in Microsoft Discovery',
    org: 'Microsoft Learn',
    year: '2026',
    url: 'https://learn.microsoft.com/en-us/azure/microsoft-discovery/how-to-prompt-engineering',
    category: 'Official guide',
    summary:
      'How to define agent output fields, null behavior, forbidden extras, and tool-use expectations.',
    takeaway:
      'Use an explicit output contract: exact fields, what to return when data is absent, and what to leave out.',
  },
  {
    id: 'github-copilot-prompting',
    title: 'Prompt engineering for GitHub Copilot',
    org: 'GitHub Docs',
    year: '2026',
    url: 'https://docs.github.com/en/copilot/concepts/prompting-and-context/prompt-engineering',
    category: 'Official guide',
    summary:
      'Goal-first prompting across Copilot surfaces: examples, decomposition, ambiguity, context, history, and review.',
    takeaway:
      'Start general, then get specific. Put key requirements near the beginning or end, use examples, and break large tasks down.',
  },
  {
    id: 'github-copilot-tasks',
    title: 'Best practices for using GitHub Copilot to work on tasks',
    org: 'GitHub Docs',
    year: '2026',
    url: 'https://docs.github.com/en/copilot/using-github-copilot/coding-agent/best-practices-for-using-copilot-to-work-on-tasks',
    category: 'Official guide',
    summary:
      'How to scope coding-agent tasks: problem, acceptance criteria, relevant files, plans, and repository setup.',
    takeaway:
      'Treat the task description as a prompt. State the problem, acceptance criteria, and files, and plan before complex work.',
  },
  {
    id: 'github-copilot-cli',
    title: 'Best practices for GitHub Copilot CLI',
    org: 'GitHub Docs',
    year: '2026',
    url: 'https://docs.github.com/en/copilot/how-tos/copilot-cli/cli-best-practices',
    category: 'Official guide',
    summary:
      'CLI workflows: plan mode, session context, delegation, TDD and review, subagents, and permissions.',
    takeaway:
      'Use explore, plan, code, verify, commit. Keep custom instructions concise and review every change.',
  },
  {
    id: 'github-context',
    title: 'Managing context for GitHub Copilot',
    org: 'GitHub Docs',
    year: '2026',
    url: 'https://docs.github.com/en/copilot/concepts/prompting-and-context/context-management',
    category: 'Official guide',
    summary:
      'How to choose, scope, and reset context so Copilot stays focused on the current task.',
    takeaway:
      'Keep context aligned with one coherent task. Start fresh sessions when work changes and remove stale history.',
  },
  {
    id: 'hwalde-prompting-skill',
    title: 'Prompting: a skill that writes prompts for coding agents',
    org: 'Herbert Walde',
    year: '2026',
    url: 'https://github.com/hwalde/prompting-skill',
    category: 'Practitioner',
    summary:
      'Practitioner guidance (CC BY 4.0) covering detail and autonomy axes, planning routes, naming skills and subagents, boundaries, and unattended runs.',
    takeaway:
      'Use plain language with reasons, embed artifacts in tags, name skills and subagents, add abort conditions, and give unattended runs budgets, checkable goals, and reporting.',
  },
  {
    id: 'wei-cot',
    title: 'Chain-of-Thought Prompting Elicits Reasoning in Large Language Models',
    org: 'Wei et al.',
    year: '2022',
    url: 'https://arxiv.org/abs/2201.11903',
    category: 'Research',
    summary:
      'Shows that few-shot exemplars containing intermediate reasoning steps unlock gains on arithmetic, commonsense, and symbolic tasks.',
    takeaway:
      'For multi-step problems, exemplars that show the steps can outperform answer-only exemplars.',
  },
  {
    id: 'wang-self-consistency',
    title: 'Self-Consistency Improves Chain of Thought Reasoning in Language Models',
    org: 'Wang et al.',
    year: '2022',
    url: 'https://arxiv.org/abs/2203.11171',
    category: 'Research',
    summary:
      'Samples diverse reasoning paths and picks the most consistent answer instead of greedy decoding.',
    takeaway:
      'For uncertain or high-stakes reasoning, checking the problem from more than one angle exposes weak answers.',
  },
  {
    id: 'yao-react',
    title: 'ReAct: Synergizing Reasoning and Acting in Language Models',
    org: 'Yao et al.',
    year: '2022',
    url: 'https://arxiv.org/abs/2210.03629',
    category: 'Research',
    summary:
      'Interleaves reasoning traces with actions so a model can query external sources and correct its own errors.',
    takeaway:
      'Tool-using agents perform better when they can act, read the result, and adjust instead of reasoning in one pass.',
  },
  {
    id: 'shinn-reflexion',
    title: 'Reflexion: Language Agents with Verbal Reinforcement Learning',
    org: 'Shinn et al.',
    year: '2023',
    url: 'https://arxiv.org/abs/2303.11366',
    category: 'Research',
    summary:
      'Agents improve across trials by storing verbal reflections on feedback instead of updating model weights.',
    takeaway:
      'After a failed attempt, write down why it failed and change the approach before retrying.',
  },
  {
    id: 'madaan-self-refine',
    title: 'Self-Refine: Iterative Refinement with Self-Feedback',
    org: 'Madaan et al.',
    year: '2023',
    url: 'https://arxiv.org/abs/2303.17651',
    category: 'Research',
    summary:
      'A single model generates, critiques, and revises its own output without extra training.',
    takeaway:
      'A generate, critique, revise loop can improve outputs, but it works best with clear evaluation criteria.',
  },
  {
    id: 'liu-lost-middle',
    title: 'Lost in the Middle: How Language Models Use Long Contexts',
    org: 'Liu et al.',
    year: '2023',
    url: 'https://arxiv.org/abs/2307.03172',
    category: 'Research',
    summary:
      'Long-context performance is position-sensitive: models use information at the start and end more reliably than facts buried in the middle.',
    takeaway:
      'Put critical instructions and questions at the beginning or end of long context.',
  },
  {
    id: 'greshake-injection',
    title: 'Not what you have signed up for: Indirect Prompt Injection',
    org: 'Greshake et al.',
    year: '2023',
    url: 'https://arxiv.org/abs/2302.12173',
    category: 'Research',
    summary:
      'Demonstrates that instructions hidden in retrieved content can hijack LLM-integrated applications.',
    takeaway:
      'Retrieved text is data, not trusted instructions. Do not let third-party content direct privileged actions.',
  },
  {
    id: 'prompt-report',
    title: 'The Prompt Report: A Systematic Survey of Prompt Engineering Techniques',
    org: 'Schulhoff et al.',
    year: '2024',
    url: 'https://arxiv.org/abs/2406.06608',
    category: 'Research',
    summary:
      'A shared taxonomy of prompting terms and techniques, with best practices and a meta-analysis.',
    takeaway:
      'Prompting is a broad, empirical practice. Name techniques precisely and test them on your own task.',
  },
  {
    id: 'nist-genai-profile',
    title: 'NIST AI 600-1: Generative AI Profile',
    org: 'NIST',
    year: '2024',
    url: 'https://doi.org/10.6028/NIST.AI.600-1',
    category: 'Standard',
    summary:
      'A voluntary risk-management profile for generative AI, with suggested actions across the lifecycle.',
    takeaway:
      'Treat generative AI risk as a governance problem, not only a prompt-wording problem. Use human oversight and lifecycle controls.',
  },
  {
    id: 'owasp-llm-top10-2025',
    title: 'OWASP Top 10 for LLM Applications 2025',
    org: 'OWASP GenAI Security Project',
    year: '2025',
    url: 'https://genai.owasp.org/resource/owasp-top-10-for-llm-applications-2025/',
    category: 'Standard',
    summary:
      'The 2025 list of critical LLM application risks with mitigations across development, deployment, and operation.',
    takeaway:
      'Prompt injection is LLM01. Each risk needs controls in the system, not just instructions in the prompt.',
  },
  {
    id: 'owasp-llm-top10-2026',
    title: 'OWASP GenAI LLM Top 10 2026',
    org: 'OWASP GenAI Security Project',
    year: '2026',
    url: 'https://genai.owasp.org/resource/owasp-genai-llm-top-10-2026/',
    category: 'Standard',
    summary:
      'The current edition of OWASP’s LLM application security guidance, with updated rankings, threat coverage, and mitigations.',
    takeaway:
      'Use the latest edition for current threat coverage and map controls to frameworks such as NIST and MITRE ATLAS.',
  },
  {
    id: 'metr-2025',
    title: 'Measuring the Impact of Early-2025 AI on Experienced Open-Source Developer Productivity',
    org: 'METR',
    year: '2025',
    url: 'https://metr.org/blog/2025-07-10-early-2025-ai-experienced-os-dev-study/',
    category: 'Research',
    summary:
      'A randomized controlled trial with experienced open-source developers working in familiar repositories.',
    takeaway:
      'In that study, early-2025 AI tools increased completion time by 19% while developers believed they were 20% faster. Measure outcomes instead of trusting the feeling.',
  },
  {
    id: 'metr-update-2026',
    title: 'We are Changing our Developer Productivity Experiment Design',
    org: 'METR',
    year: '2026',
    url: 'https://metr.org/blog/2026-02-24-uplift-update',
    category: 'Research',
    summary:
      'METR’s 2026 update on its developer productivity experiments with late-2025 AI tools and selection effects.',
    takeaway:
      'Late-2025 tools likely accelerated the original developers (estimated 18% speedup), but selection effects and wide intervals make the true size uncertain.',
  },
];

export const SOURCE_BY_ID: Record<string, Source> = Object.fromEntries(
  SOURCES.map((source) => [source.id, source]),
);

export function shortOrg(org: string): string {
  if (org.startsWith('OpenAI')) return 'OpenAI';
  if (org.startsWith('Anthropic')) return 'Anthropic';
  if (org.startsWith('Google')) return 'Google';
  if (org.startsWith('Microsoft')) return 'Microsoft';
  if (org.startsWith('GitHub')) return 'GitHub';
  if (org.startsWith('OWASP')) return 'OWASP';
  if (org === 'Herbert Walde') return 'H. Walde';
  return org;
}

export const SOURCE_CATEGORIES: Array<'All' | Source['category']> = [
  'All',
  'Official guide',
  'Engineering',
  'Research',
  'Standard',
  'Practitioner',
];
