import { readFileSync } from 'node:fs';
import { forgePrompt, getInputIssue } from '../../../src/lib/forge';
import { HABITS } from '../../../src/data/habits';
import {
  DEFAULT_TOGGLES,
  PRESETS,
  TOGGLE_BY_ID,
  TOGGLE_IDS,
  findPresetId,
  normalizeToggles,
  togglesForPreset,
} from '../../../src/data/toggles';
import type { CustomDirective, PresetId, ToggleId, Toggles } from '../../../src/types';

const PRESET_IDS = PRESETS.map((preset) => preset.id);

interface Options {
  prompt?: string;
  file?: string;
  preset?: string;
  toggles: Array<[string, string]>;
  habits: string[];
  adds: string[];
  date?: string;
  json: boolean;
  list?: string;
  help: boolean;
}

function fail(message: string, code = 2): never {
  process.stderr.write(`PROmpt: ${message}\n`);
  process.exit(code);
}

const HELP = `PROmpt — turn a rough ask into a dated, structured prompt brief.

USAGE
  node forge.mjs --prompt "<rough ask>" [options]
  node forge.mjs --json <<'EOF'
  { "prompt": "<rough ask>", "preset": "ship", "toggles": { "push": true } }
  EOF
  cat ask.txt | node forge.mjs --preset quick

INPUT
  --prompt <text>       The rough ask. Keep slash commands such as /research at the start.
  --file <path>         Read the rough ask from a UTF-8 file.
  (piped stdin)         Plain text, or a JSON object with: prompt, preset, toggles (object),
                        habits (array of habit ids), directives (strings or { title, snippet }), date.

OPTIONS
  --preset <id>         default | quick | ship | autopilot  (default: default)
  --toggle <id=on|off>  Override one switch. Repeatable. "push" on also turns "commit" on;
                        "commit" off also turns "push" off.
  --habit <id>          Add a Mega Library habit directive. Repeatable. See --list habits.
  --add "<line>"        Add a custom directive line to "How to work". Repeatable.
  --date <YYYY-MM-DD>   Date to stamp. Defaults to today's local date.
  --json                Print the full result as JSON (text, intent, scores, switches).
  --list [section]      List presets | toggles | commands | habits | all.
  -h, --help            Show this help.

OUTPUT
  Plain text on stdout by default: the forged prompt, ready to copy.
  Exit code 0 on success, 2 on a bad option or an empty/bare-slash ask.`;

function parseArgs(argv: string[]): Options {
  const options: Options = { toggles: [], habits: [], adds: [], json: false, help: false };

  for (let i = 0; i < argv.length; i += 1) {
    const raw = argv[i];
    const equals = raw.indexOf('=');
    const flag = raw.startsWith('--') && equals > 0 ? raw.slice(0, equals) : raw;
    const inline = raw.startsWith('--') && equals > 0 ? raw.slice(equals + 1) : undefined;

    const take = (): string => {
      if (inline !== undefined) return inline;
      const next = argv[i + 1];
      if (next === undefined) fail(`${flag} needs a value. Run with --help.`);
      i += 1;
      return next;
    };

    switch (flag) {
      case '--prompt':
        options.prompt = take();
        break;
      case '--file':
        options.file = take();
        break;
      case '--preset':
        options.preset = take();
        break;
      case '--toggle': {
        const value = take();
        const split = value.indexOf('=');
        if (split < 1) fail('--toggle needs <id>=on|off, for example --toggle push=on.');
        options.toggles.push([value.slice(0, split), value.slice(split + 1)]);
        break;
      }
      case '--habit':
        options.habits.push(take());
        break;
      case '--add':
        options.adds.push(take());
        break;
      case '--date':
        options.date = take();
        break;
      case '--json':
        options.json = true;
        break;
      case '--list': {
        if (inline !== undefined) {
          options.list = inline;
        } else if (argv[i + 1] && !argv[i + 1].startsWith('--')) {
          i += 1;
          options.list = argv[i];
        } else {
          options.list = 'all';
        }
        break;
      }
      case '--help':
      case '-h':
        options.help = true;
        break;
      default:
        fail(`Unknown option: ${raw}. Run with --help.`);
    }
  }

  return options;
}

function parseBool(value: string, source: string): boolean {
  const clean = value.trim().toLowerCase();
  if (['on', 'true', '1', 'yes'].includes(clean)) return true;
  if (['off', 'false', '0', 'no'].includes(clean)) return false;
  fail(`${source} needs on or off, not "${value}".`);
}

function parseDate(value: string): Date {
  const match = value.match(/^(\d{4})-(\d{2})-(\d{2})$/);
  if (!match) fail('--date needs YYYY-MM-DD, for example 2026-12-29.');
  const year = Number(match[1]);
  const month = Number(match[2]);
  const day = Number(match[3]);
  const date = new Date(year, month - 1, day);
  if (date.getFullYear() !== year || date.getMonth() !== month - 1 || date.getDate() !== day) {
    fail(`Invalid date: ${value}. Use a real calendar date in YYYY-MM-DD form.`);
  }
  return date;
}

function printList(section: string): void {
  const sections: Record<string, () => string> = {
    presets: () =>
      [
        'PRESETS (use with --preset <id>)',
        ...PRESETS.map((preset) => `  ${preset.id.padEnd(10)} ${preset.label}: ${preset.blurb}`),
      ].join('\n'),
    toggles: () =>
      [
        'TOGGLES (use with --toggle <id>=on|off)',
        ...TOGGLE_IDS.map((id) => {
          const def = TOGGLE_BY_ID[id];
          const state = DEFAULT_TOGGLES[id] ? 'on' : 'off';
          return `  ${id.padEnd(10)} [${def.group}] ${def.label} (default ${state}): ${def.description}`;
        }),
      ].join('\n'),
    commands: () =>
      [
        'SLASH COMMANDS (type at the start of the prompt)',
        '  /research   Research brief. Also turns live research on.',
        '  /fix        Bug fix.',
        '  /build      Product build.',
        '  /review     Review.',
        '  /write      Writing and planning.',
        '  /analyze    Data analysis.',
        '  /refactor   Refactor.',
      ].join('\n'),
    habits: () =>
      [
        'HABITS (use with --habit <id>)',
        ...HABITS.map((habit) => `  ${habit.id.padEnd(36)} ${habit.category}: ${habit.title}`),
      ].join('\n'),
  };

  const key = section.trim().toLowerCase();
  let out: string;
  if (key === 'all' || key === 'controls') {
    out = Object.values(sections)
      .map((build) => build())
      .join('\n\n');
  } else if (sections[key]) {
    out = sections[key]();
  } else {
    fail(`Unknown list section: ${section}. Use presets, toggles, commands, habits, or all.`);
  }
  process.stdout.write(`${out}\n`);
}

function main(): void {
  const options = parseArgs(process.argv.slice(2));

  if (options.help) {
    process.stdout.write(`${HELP}\n`);
    return;
  }
  if (options.list) {
    printList(options.list);
    return;
  }

  let jsonInput: Record<string, unknown> | null = null;
  let pipedText: string | undefined;

  if (options.prompt === undefined && options.file === undefined && !process.stdin.isTTY) {
    let stdinText = '';
    try {
      stdinText = readFileSync(0, 'utf8');
    } catch {
      stdinText = '';
    }
    if (stdinText.trim()) {
      if (stdinText.trimStart().startsWith('{')) {
        try {
          const parsed: unknown = JSON.parse(stdinText);
          if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
            fail('JSON input on stdin must be an object.');
          }
          jsonInput = parsed as Record<string, unknown>;
        } catch (error) {
          if (error instanceof SyntaxError) fail(`Could not parse JSON on stdin: ${error.message}`);
          throw error;
        }
      } else {
        pipedText = stdinText;
      }
    }
  }

  let prompt: string | undefined =
    options.prompt ??
    (typeof jsonInput?.prompt === 'string' ? jsonInput.prompt : undefined) ??
    pipedText;

  if (options.file !== undefined) {
    try {
      prompt = readFileSync(options.file, 'utf8');
    } catch {
      fail(`Could not read file: ${options.file}`);
    }
  }

  if (prompt === undefined || !prompt.trim()) {
    fail('No prompt. Pass --prompt "<ask>", --file <path>, or pipe text or JSON on stdin.');
  }

  const issue = getInputIssue(prompt);
  if (issue) fail(issue);

  // Preset
  const rawPreset = options.preset ?? (jsonInput?.preset !== undefined ? jsonInput.preset : undefined);
  let presetId: PresetId | null = null;
  if (rawPreset !== undefined) {
    if (typeof rawPreset !== 'string' || !PRESET_IDS.includes(rawPreset as PresetId)) {
      fail(`Unknown preset "${String(rawPreset)}". Use default, quick, ship, or autopilot.`);
    }
    presetId = rawPreset as PresetId;
  }

  const toggles: Toggles = presetId ? togglesForPreset(presetId) : { ...DEFAULT_TOGGLES };

  const applyToggle = (id: string, value: boolean): void => {
    if (!TOGGLE_IDS.includes(id as ToggleId)) {
      fail(`Unknown toggle "${id}". Run --list toggles to see valid ids.`);
    }
    const key = id as ToggleId;
    toggles[key] = value;
    if (key === 'commit' && !value) toggles.push = false;
    if (key === 'push' && value) toggles.commit = true;
  };

  if (jsonInput?.toggles !== undefined) {
    const raw = jsonInput.toggles;
    if (!raw || typeof raw !== 'object' || Array.isArray(raw)) {
      fail('JSON "toggles" must be an object of toggle ids and true/false values.');
    }
    for (const [id, value] of Object.entries(raw as Record<string, unknown>)) {
      if (typeof value !== 'boolean') fail(`Toggle "${id}" must be true or false.`);
      applyToggle(id, value);
    }
  }

  for (const [id, value] of options.toggles) {
    applyToggle(id, parseBool(value, `--toggle ${id}`));
  }

  const finalToggles = normalizeToggles(toggles);

  // Directives: habits first, then JSON directives, then --add lines.
  const directives: CustomDirective[] = [];
  const addDirective = (directive: CustomDirective): void => {
    if (!directives.some((item) => item.id === directive.id)) directives.push(directive);
  };

  const habitIds: string[] = [...options.habits];
  if (jsonInput?.habits !== undefined) {
    if (!Array.isArray(jsonInput.habits) || jsonInput.habits.some((item) => typeof item !== 'string')) {
      fail('JSON "habits" must be an array of habit ids.');
    }
    habitIds.unshift(...(jsonInput.habits as string[]));
  }
  for (const id of habitIds) {
    const habit = HABITS.find((item) => item.id === id);
    if (!habit) fail(`Unknown habit "${id}". Run --list habits to see valid ids.`);
    addDirective({ id: habit.id, title: habit.title, snippet: habit.directive });
  }

  if (jsonInput?.directives !== undefined) {
    if (!Array.isArray(jsonInput.directives)) {
      fail('JSON "directives" must be an array of strings or { title, snippet } objects.');
    }
    jsonInput.directives.forEach((item, index) => {
      if (typeof item === 'string' && item.trim()) {
        addDirective({
          id: `json-directive-${index + 1}`,
          title: item.trim().slice(0, 48),
          snippet: item,
        });
      } else if (item && typeof item === 'object' && !Array.isArray(item)) {
        const record = item as Record<string, unknown>;
        if (typeof record.snippet !== 'string' || !record.snippet.trim()) {
          fail(`JSON directive ${index + 1} needs a non-empty "snippet" string.`);
        }
        addDirective({
          id: typeof record.id === 'string' ? record.id : `json-directive-${index + 1}`,
          title:
            typeof record.title === 'string' && record.title.trim()
              ? record.title.trim()
              : record.snippet.trim().slice(0, 48),
          snippet: record.snippet,
        });
      } else {
        fail(`JSON directive ${index + 1} must be a string or { title, snippet } object.`);
      }
    });
  }

  options.adds.forEach((text, index) => {
    if (text.trim()) {
      addDirective({
        id: `custom-${index + 1}`,
        title: text.trim().slice(0, 48),
        snippet: text,
      });
    }
  });

  // Date
  const rawDate = options.date ?? (jsonInput?.date !== undefined ? jsonInput.date : undefined);
  let date = new Date();
  if (rawDate !== undefined) {
    if (typeof rawDate !== 'string') fail('--date needs YYYY-MM-DD, for example 2026-12-29.');
    date = parseDate(rawDate);
  }

  const forged = forgePrompt(prompt, finalToggles, directives, date);
  if (!forged) fail(getInputIssue(prompt) ?? 'The prompt is empty.');

  if (!options.json) {
    process.stdout.write(`${forged.text}\n`);
    return;
  }

  const result = {
    intent: forged.intent,
    intentLabel: forged.intentLabel,
    dateLabel: forged.dateLabel,
    isoDate: forged.isoDate,
    rawScore: forged.rawScore,
    score: forged.score,
    words: forged.words,
    tokens: forged.tokens,
    preset: findPresetId(finalToggles),
    toggles: finalToggles,
    directives: directives.map((item) => ({ id: item.id, title: item.title })),
    upgrades: forged.upgrades,
    text: forged.text,
  };
  process.stdout.write(`${JSON.stringify(result, null, 2)}\n`);
}

main();
