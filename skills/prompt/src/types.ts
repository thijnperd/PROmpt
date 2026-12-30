export type View = 'forge' | 'library' | 'sources';

export type Intent =
  | 'build'
  | 'bugfix'
  | 'refactor'
  | 'research'
  | 'review'
  | 'writing'
  | 'data'
  | 'general';

export type ToggleId =
  | 'research'
  | 'plan'
  | 'questions'
  | 'explore'
  | 'subagents'
  | 'tdd'
  | 'docs'
  | 'security'
  | 'selfReview'
  | 'report'
  | 'budget'
  | 'commit'
  | 'push';

export type Toggles = Record<ToggleId, boolean>;

export type PresetId = 'default' | 'quick' | 'ship' | 'autopilot';

export interface CustomDirective {
  id: string;
  title: string;
  snippet: string;
}

export type SourceCategory =
  | 'Official guide'
  | 'Engineering'
  | 'Research'
  | 'Standard'
  | 'Practitioner';

export interface Source {
  id: string;
  title: string;
  org: string;
  year: string;
  url: string;
  category: SourceCategory;
  summary: string;
  takeaway: string;
}

export type HabitCategory =
  | 'Foundations'
  | 'Context'
  | 'Structure'
  | 'Reasoning'
  | 'Agents & tools'
  | 'Coding workflow'
  | 'Safety & trust'
  | 'Iteration';

export interface Habit {
  id: string;
  title: string;
  category: HabitCategory;
  summary: string;
  whenToUse: string;
  directive: string;
  sourceIds: string[];
}

export type TemplateCategory =
  | 'Build'
  | 'Fix'
  | 'Review'
  | 'Research'
  | 'Write'
  | 'Plan'
  | 'Data';

export interface Template {
  id: string;
  title: string;
  category: TemplateCategory;
  blurb: string;
  raw: string;
  preset: PresetId;
}

export interface PromptSection {
  title: string;
  body: string;
}

export interface ForgedPrompt {
  text: string;
  sections: PromptSection[];
  intent: Intent;
  intentLabel: string;
  rawScore: number;
  score: number;
  words: number;
  tokens: number;
  upgrades: string[];
  dateLabel: string;
  isoDate: string;
}
