import { useCallback, useEffect, useMemo, useState } from 'react';
import { Header } from './components/Header';
import { Footer } from './components/Footer';
import { Forge } from './components/Forge';
import { Library } from './components/Library';
import { SourcesView } from './components/Sources';
import { useStoredState } from './lib/useStoredState';
import { forgePrompt, getInputIssue } from './lib/forge';
import {
  DEFAULT_TOGGLES,
  findPresetId,
  normalizeToggles,
  togglesForPreset,
} from './data/toggles';
import { INITIAL_PROMPT } from './data/samples';
import type {
  CustomDirective,
  Habit,
  PresetId,
  Template,
  ToggleId,
  Toggles,
  View,
} from './types';

function readViewFromHash(): View {
  const hash = window.location.hash.replace(/^#\/?/, '').toLowerCase();
  return hash === 'library' || hash === 'sources' ? hash : 'forge';
}

function sanitizeDirectives(value: CustomDirective[]): CustomDirective[] {
  if (!Array.isArray(value)) return [];
  return value.filter(
    (item) =>
      item &&
      typeof item.id === 'string' &&
      typeof item.title === 'string' &&
      typeof item.snippet === 'string',
  );
}

export default function App() {
  const [view, setView] = useState<View>(() => readViewFromHash());
  const [now, setNow] = useState(() => new Date());

  const [rawPrompt, setRawPrompt] = useStoredState<string>('prompt-forge.raw.v1', INITIAL_PROMPT);
  const [storedToggles, setStoredToggles] = useStoredState<Toggles>(
    'prompt-forge.toggles.v1',
    DEFAULT_TOGGLES,
  );
  const [storedDirectives, setStoredDirectives] = useStoredState<CustomDirective[]>(
    'prompt-forge.directives.v1',
    [],
  );

  useEffect(() => {
    const onHashChange = () => {
      setView(readViewFromHash());
      window.scrollTo(0, 0);
    };
    window.addEventListener('hashchange', onHashChange);
    return () => window.removeEventListener('hashchange', onHashChange);
  }, []);

  useEffect(() => {
    const timer = window.setInterval(() => setNow(new Date()), 30_000);
    return () => window.clearInterval(timer);
  }, []);

  const toggles = useMemo(
    () => normalizeToggles({ ...DEFAULT_TOGGLES, ...(storedToggles ?? {}) }),
    [storedToggles],
  );
  const customDirectives = useMemo(() => sanitizeDirectives(storedDirectives), [storedDirectives]);
  const addedIds = useMemo(() => customDirectives.map((item) => item.id), [customDirectives]);
  const activePreset = useMemo(() => findPresetId(toggles), [toggles]);

  const forged = useMemo(
    () => forgePrompt(rawPrompt ?? '', toggles, customDirectives, now),
    [rawPrompt, toggles, customDirectives, now],
  );
  const issue = getInputIssue(rawPrompt ?? '');

  const handleToggle = useCallback(
    (id: ToggleId, value: boolean) => {
      setStoredToggles((previous) => {
        const next: Toggles = {
          ...DEFAULT_TOGGLES,
          ...(previous ?? {}),
          [id]: value,
        };
        if (id === 'commit' && !value) next.push = false;
        if (id === 'push' && value) next.commit = true;
        return normalizeToggles(next);
      });
    },
    [setStoredToggles],
  );

  const handlePreset = useCallback(
    (id: PresetId) => {
      setStoredToggles(togglesForPreset(id));
    },
    [setStoredToggles],
  );

  const handleRemoveDirective = useCallback(
    (id: string) => {
      setStoredDirectives((previous) => sanitizeDirectives(previous).filter((item) => item.id !== id));
    },
    [setStoredDirectives],
  );

  const handleClearDirectives = useCallback(() => {
    setStoredDirectives([]);
  }, [setStoredDirectives]);

  const handleToggleHabit = useCallback(
    (habit: Habit) => {
      setStoredDirectives((previous) => {
        const list = sanitizeDirectives(previous);
        if (list.some((item) => item.id === habit.id)) {
          return list.filter((item) => item.id !== habit.id);
        }
        return [...list, { id: habit.id, title: habit.title, snippet: habit.directive }];
      });
    },
    [setStoredDirectives],
  );

  const handleLoadTemplate = useCallback(
    (template: Template) => {
      setRawPrompt(template.raw);
      setStoredToggles(togglesForPreset(template.preset));
      setStoredDirectives([]);
      if (window.location.hash !== '#forge') {
        window.location.hash = 'forge';
      } else {
        setView('forge');
        window.scrollTo(0, 0);
      }
    },
    [setRawPrompt, setStoredToggles, setStoredDirectives],
  );

  return (
    <div className="app">
      <a className="skip-link" href="#main-content">
        Skip to content
      </a>
      <Header view={view} today={now} />

      <main id="main-content" className="main-content">
        {view === 'forge' && (
          <Forge
            rawPrompt={rawPrompt ?? ''}
            onRawChange={setRawPrompt}
            toggles={toggles}
            activePreset={activePreset}
            customDirectives={customDirectives}
            onToggle={handleToggle}
            onPreset={handlePreset}
            onRemoveDirective={handleRemoveDirective}
            onClearDirectives={handleClearDirectives}
            forged={forged}
            issue={issue}
            today={now}
          />
        )}

        {view === 'library' && (
          <Library
            addedIds={addedIds}
            onToggleHabit={handleToggleHabit}
            onLoadTemplate={handleLoadTemplate}
          />
        )}

        {view === 'sources' && <SourcesView />}
      </main>

      <Footer />
    </div>
  );
}
