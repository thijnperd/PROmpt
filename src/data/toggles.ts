import type { PresetId, ToggleId, Toggles } from '../types';

export interface ToggleDef {
  id: ToggleId;
  label: string;
  description: string;
  group: 'think' | 'build' | 'ship';
}

export interface ToggleGroup {
  id: 'think' | 'build' | 'ship';
  title: string;
  blurb: string;
}

export interface Preset {
  id: PresetId;
  label: string;
  blurb: string;
  toggles: Toggles;
}

export const TOGGLE_IDS: ToggleId[] = [
  'research',
  'plan',
  'questions',
  'explore',
  'subagents',
  'tdd',
  'docs',
  'security',
  'selfReview',
  'report',
  'budget',
  'commit',
  'push',
];

const BASE_OFF: Toggles = {
  research: false,
  plan: false,
  questions: false,
  explore: false,
  subagents: false,
  tdd: false,
  docs: false,
  security: false,
  selfReview: false,
  report: false,
  budget: false,
  commit: false,
  push: false,
};

/**
 * Push to main always includes a local commit. Keep the switches consistent.
 */
export function normalizeToggles(toggles: Toggles): Toggles {
  return {
    ...toggles,
    commit: toggles.commit || toggles.push,
  };
}

export const DEFAULT_TOGGLES: Toggles = normalizeToggles({
  ...BASE_OFF,
  research: true,
  plan: true,
  questions: true,
  explore: true,
  subagents: true,
  selfReview: true,
  report: true,
  budget: true,
});

export const PRESETS: Preset[] = [
  {
    id: 'default',
    label: 'Smart default',
    blurb: 'Balanced for most asks: research, plan, delegate, verify, and hand off.',
    toggles: DEFAULT_TOGGLES,
  },
  {
    id: 'quick',
    label: 'Quick fix',
    blurb: 'Small, low-risk changes. Skip the ceremony, keep the self-check.',
    toggles: normalizeToggles({
      ...BASE_OFF,
      explore: true,
      selfReview: true,
      report: true,
      budget: true,
    }),
  },
  {
    id: 'ship',
    label: 'Ship it',
    blurb: 'Full quality pass — tests, docs, security, self-review — then commit locally. You push when ready.',
    toggles: normalizeToggles({
      ...BASE_OFF,
      research: true,
      plan: true,
      questions: true,
      explore: true,
      subagents: true,
      tdd: true,
      docs: true,
      security: true,
      selfReview: true,
      report: true,
      budget: true,
      commit: true,
    }),
  },
  {
    id: 'autopilot',
    label: 'Let it run',
    blurb: 'No check-ins. Every quality pass on, then commit and push to main. Give it a tight scope.',
    toggles: normalizeToggles({
      ...BASE_OFF,
      research: true,
      plan: true,
      questions: false,
      explore: true,
      subagents: true,
      tdd: true,
      docs: true,
      security: true,
      selfReview: true,
      report: true,
      budget: true,
      commit: true,
      push: true,
    }),
  },
];

export const TOGGLE_DEFS: ToggleDef[] = [
  {
    id: 'research',
    label: 'Live research',
    description: 'Search current primary sources. Cite dated links and separate fact from inference.',
    group: 'think',
  },
  {
    id: 'plan',
    label: 'Plan first',
    description: 'Outline approach, risks, and the success check before starting. Then carry it out.',
    group: 'think',
  },
  {
    id: 'questions',
    label: 'Ask if blocked',
    description: 'Ask up to 3 questions only when a wrong guess would derail the work. Otherwise assume and state it.',
    group: 'think',
  },
  {
    id: 'explore',
    label: 'Read first',
    description: 'Inspect the repo, docs, or data first. Reuse existing patterns instead of inventing new ones.',
    group: 'think',
  },
  {
    id: 'subagents',
    label: 'Use subagents',
    description: 'Delegate independent work in parallel. One owner per file; the lead agent integrates and verifies.',
    group: 'build',
  },
  {
    id: 'tdd',
    label: 'Test-first (TDD)',
    description: 'Write a failing test first, make it pass, then refactor. Never weaken or skip tests.',
    group: 'build',
  },
  {
    id: 'docs',
    label: 'Update docs',
    description: 'Update the README, changelog, examples, and comments your change makes stale.',
    group: 'build',
  },
  {
    id: 'security',
    label: 'Security pass',
    description: 'Check secrets, input handling, auth, injection, permissions, and dependencies before shipping.',
    group: 'build',
  },
  {
    id: 'selfReview',
    label: 'Self-review loop',
    description: 'Re-read the ask, review your own work, fix gaps, then re-run the affected checks.',
    group: 'ship',
  },
  {
    id: 'report',
    label: 'Handoff report',
    description: 'End with a structured handoff: what was delivered, evidence, and open items.',
    group: 'ship',
  },
  {
    id: 'budget',
    label: 'Stop rules',
    description: 'Cap loops and retries. Change approach or stop with evidence when blocked instead of spinning.',
    group: 'ship',
  },
  {
    id: 'commit',
    label: 'Commit locally',
    description: 'Stage only task files and write a clear commit. Do not push.',
    group: 'ship',
  },
  {
    id: 'push',
    label: 'Push to main',
    description: 'Fetch, verify, commit, and push to main. Never force-push. Stop and report on conflicts.',
    group: 'ship',
  },
];

export const TOGGLE_BY_ID: Record<ToggleId, ToggleDef> = Object.fromEntries(
  TOGGLE_DEFS.map((def) => [def.id, def]),
) as Record<ToggleId, ToggleDef>;

export const TOGGLE_GROUPS: ToggleGroup[] = [
  {
    id: 'think',
    title: 'Think & research',
    blurb: 'How the agent gets its bearings before it acts.',
  },
  {
    id: 'build',
    title: 'Build & delegate',
    blurb: 'How work gets split, tested, documented, and checked.',
  },
  {
    id: 'ship',
    title: 'Review & ship',
    blurb: 'How the agent finishes, reports, and handles Git.',
  },
];

export const LOCKED_CONTROLS = [
  {
    title: "Today's date",
    detail: 'Stamped from this browser with a freshness rule. No stale guessing.',
  },
  {
    title: 'Scope guardrail',
    detail: 'Stay inside the request. Touch nothing unrelated.',
  },
  {
    title: 'Evidence only',
    detail: 'Never claim a fact, check, or result that was not verified.',
  },
];

export function togglesForPreset(id: PresetId): Toggles {
  const preset = PRESETS.find((item) => item.id === id) ?? PRESETS[0];
  return normalizeToggles({ ...preset.toggles });
}

export function findPresetId(toggles: Toggles): PresetId | 'custom' {
  const normalized = normalizeToggles(toggles);
  const match = PRESETS.find((preset) =>
    TOGGLE_IDS.every((id) => preset.toggles[id] === normalized[id]),
  );
  return match ? match.id : 'custom';
}
