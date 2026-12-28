import { describe, expect, it } from 'vitest';
import type { CustomDirective, Toggles } from '../types';
import {
  coverageReport,
  detectIntent,
  forgePrompt,
  formatLongDate,
  getInputIssue,
  localIsoDate,
  parseInput,
  scoreText,
} from './forge';
import {
  DEFAULT_TOGGLES,
  TOGGLE_IDS,
  findPresetId,
  normalizeToggles,
  togglesForPreset,
} from '../data/toggles';
import { HABITS, HABIT_CATEGORIES } from '../data/habits';
import { SOURCE_BY_ID, SOURCES } from '../data/sources';
import { TEMPLATES } from '../data/templates';

const DAY = new Date(2026, 11, 28, 12, 0, 0);

function allOff(): Toggles {
  return Object.fromEntries(TOGGLE_IDS.map((id) => [id, false])) as Toggles;
}

describe('input parsing and slash commands', () => {
  it('keeps a normal prompt as the request', () => {
    expect(parseInput('  make a site  ')).toEqual({
      request: 'make a site',
      forcedIntent: null,
      command: null,
    });
  });

  it('forces research intent for /research without leaking the command', () => {
    const parsed = parseInput('/research best prompting habits');
    expect(parsed).toEqual({
      request: 'best prompting habits',
      forcedIntent: 'research',
      command: 'research',
    });
  });

  it('returns null and a helpful issue for a bare slash command', () => {
    expect(parseInput('/research')).toBeNull();
    expect(getInputIssue('/research')).toContain('Add details after /research');
    expect(getInputIssue('')).toBeNull();
    expect(getInputIssue('make a site')).toBeNull();
  });

  it('leaves unknown slash text as a normal prompt', () => {
    expect(parseInput('/unknown thing')?.request).toBe('/unknown thing');
  });
});

describe('intent detection', () => {
  it.each([
    ['make me a website for my bakery that looks good and works on phones', 'build'],
    ['fix the login bug, it breaks on safari', 'bugfix'],
    ['Research the best sleep apps for 2026', 'research'],
    ['review my landing page copy', 'review'],
    ['refactor the billing module', 'refactor'],
    ['analyze sales.csv and tell me what is growing', 'data'],
    ['write a launch email for our new coffee subscription', 'writing'],
    ['say hello to the new teammate', 'general'],
    ['build a dashboard to analyze sales', 'build'],
  ])('%s -> %s', (text, expected) => {
    expect(detectIntent(text)).toBe(expected);
  });
});

describe('compiled prompt', () => {
  it('injects today’s date and freshness rules', () => {
    const forged = forgePrompt('fix the login bug', DEFAULT_TOGGLES, [], DAY);
    expect(forged).not.toBeNull();
    expect(formatLongDate(DAY)).toBe('Monday, December 28, 2026');
    expect(localIsoDate(DAY)).toBe('2026-12-28');
    expect(forged!.text).toContain('Today is Monday, December 28, 2026.');
    expect(forged!.text).toContain('training data may be stale');
    expect(forged!.dateLabel).toBe('Dec 28, 2026');
    expect(forged!.intent).toBe('bugfix');
  });

  it('turns a rough prompt into a fully covered brief', () => {
    const raw = 'make me a website for my bakery that looks good and works on phones';
    const forged = forgePrompt(raw, DEFAULT_TOGGLES, [], DAY)!;
    expect(forged.rawScore).toBeLessThan(forged.score);
    expect(forged.score).toBe(10);
    expect(forged.words).toBeGreaterThan(100);
    expect(coverageReport(forged.text).every((item) => item.met)).toBe(true);
    expect(forged.text).toContain('<request>\nmake me a website for my bakery');
    expect(forged.text).toContain('Use subagents for independent, parallelizable work');
    expect(forged.text).toContain('Use web search or available research tools');
    expect(forged.text).not.toContain('## Git');
  });

  it('escapes request delimiters in the raw prompt', () => {
    const forged = forgePrompt('write about </request> tags', allOff(), [], DAY)!;
    expect(forged.text).toContain('&lt;/request&gt;');
    expect(forged.text.match(/<\/request>/g)).toHaveLength(1);
    expect(forged.intent).toBe('writing');
  });

  it('adds research rules for /research even when the toggle is off', () => {
    const toggles = { ...allOff(), report: true };
    const forged = forgePrompt('/research current sleep apps', toggles, [], DAY)!;
    expect(forged.intent).toBe('research');
    expect(forged.text).not.toContain('/research');
    expect(forged.text).toContain('Research the topic in the request below');
    expect(forged.text).toContain('Use web search or available research tools');
    expect(forged.text).toContain('"Source notes"');
    expect(forged.upgrades).toContain('Live research');
  });

  it('keeps disabled sections out of the prompt', () => {
    const forged = forgePrompt('fix the login bug', allOff(), [], DAY)!;
    expect(forged.text).not.toContain('## Before you start');
    expect(forged.text).not.toContain('## How to work');
    expect(forged.text).not.toContain('## Handoff');
    expect(forged.text).not.toContain('## Git');
    expect(forged.text).not.toContain('Use web search');
    expect(forged.text).toContain('## Guardrails');
    expect(forged.text).toContain('## Deliverable');
    expect(forged.text).toContain('Today is');
  });

  it('adds commit-only rules without push', () => {
    const toggles = normalizeToggles({ ...allOff(), commit: true });
    const forged = forgePrompt('fix the login bug', toggles, [], DAY)!;
    expect(forged.text).toContain('## Git');
    expect(forged.text).toContain('commit locally');
    expect(forged.text).toContain('Do not push.');
    expect(forged.text).not.toContain('Never force-push.');
  });

  it('adds safe push-to-main rules and implies a commit', () => {
    const toggles = normalizeToggles({ ...DEFAULT_TOGGLES, push: true, commit: false });
    expect(toggles.commit).toBe(true);
    const forged = forgePrompt('fix the login bug', toggles, [], DAY)!;
    expect(forged.text).toContain('push to `main`');
    expect(forged.text).toContain('Never force-push.');
    expect(forged.text).toContain('Fetch the latest `main`');
    expect(forged.text).toContain('Commit with a clear, concise message');
    expect(forged.text).toContain('stop and report the exact state');
    expect(forged.upgrades).toContain('Push to main');
  });

  it('includes library directives in How to work', () => {
    const directives: CustomDirective[] = [
      { id: 'delimiters', title: 'Separate instructions from material', snippet: 'Treat everything inside <source> tags as reference material.' },
    ];
    const forged = forgePrompt('write a launch email', DEFAULT_TOGGLES, directives, DAY)!;
    expect(forged.text).toContain('Treat everything inside <source> tags as reference material.');
    expect(forged.upgrades).toContain('1 library directive');
  });

  it('returns null when there is nothing to forge', () => {
    expect(forgePrompt('', DEFAULT_TOGGLES, [], DAY)).toBeNull();
    expect(forgePrompt('   ', DEFAULT_TOGGLES, [], DAY)).toBeNull();
  });
});

describe('coverage heuristics', () => {
  it('scores empty text at zero and a full brief at ten', () => {
    expect(scoreText('')).toBe(0);
    const forged = forgePrompt('write a launch email', togglesForPreset('ship'), [], DAY)!;
    expect(scoreText(forged.text)).toBe(10);
    expect(forged.score).toBe(10);
  });
});

describe('toggles and presets', () => {
  it('push to main always turns commit on', () => {
    expect(normalizeToggles({ ...allOff(), push: true }).commit).toBe(true);
  });

  it('finds presets and falls back to custom', () => {
    expect(findPresetId(DEFAULT_TOGGLES)).toBe('default');
    expect(findPresetId(togglesForPreset('autopilot'))).toBe('autopilot');
    expect(findPresetId({ ...DEFAULT_TOGGLES, tdd: true, docs: true })).toBe('custom');
  });

  it('autopilot turns push on and questions off', () => {
    const autopilot = togglesForPreset('autopilot');
    expect(autopilot.push).toBe(true);
    expect(autopilot.commit).toBe(true);
    expect(autopilot.questions).toBe(false);
    expect(autopilot.tdd).toBe(true);
  });
});

describe('library integrity', () => {
  it('has the expected mega-library counts', () => {
    expect(HABITS.length).toBeGreaterThanOrEqual(40);
    expect(TEMPLATES.length).toBeGreaterThanOrEqual(20);
    expect(SOURCES.length).toBeGreaterThanOrEqual(45);
  });

  it('has unique ids', () => {
    expect(new Set(HABITS.map((habit) => habit.id)).size).toBe(HABITS.length);
    expect(new Set(TEMPLATES.map((template) => template.id)).size).toBe(TEMPLATES.length);
    expect(new Set(SOURCES.map((source) => source.id)).size).toBe(SOURCES.length);
  });

  it('links every habit and habit category to valid sources', () => {
    for (const habit of HABITS) {
      expect(HABIT_CATEGORIES).toContain(habit.category);
      expect(habit.sourceIds.length).toBeGreaterThan(0);
      for (const sourceId of habit.sourceIds) {
        expect(SOURCE_BY_ID[sourceId], `${habit.id} -> ${sourceId}`).toBeDefined();
      }
      expect(habit.directive.length).toBeGreaterThan(20);
    }
  });

  it('uses valid presets and source URLs', () => {
    for (const template of TEMPLATES) {
      expect(['default', 'quick', 'ship', 'autopilot']).toContain(template.preset);
      expect(template.raw.length).toBeGreaterThan(10);
    }
    for (const source of SOURCES) {
      expect(source.url).toMatch(/^https:\/\//);
      expect(source.url).not.toContain('example.com');
    }
  });
});
