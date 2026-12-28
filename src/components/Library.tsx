import { useDeferredValue, useMemo, useState } from 'react';
import { ArrowUpRight, BookOpen, Check, ExternalLink, Plus, Search, Wand2, X } from 'lucide-react';
import type { Habit, Source, Template } from '../types';
import { HABITS, HABIT_CATEGORIES } from '../data/habits';
import { TEMPLATES, TEMPLATE_CATEGORIES } from '../data/templates';
import { PRESETS } from '../data/toggles';
import { SOURCE_BY_ID, SOURCES, shortOrg } from '../data/sources';
import { slugify } from '../lib/slug';

interface LibraryProps {
  addedIds: string[];
  onToggleHabit: (habit: Habit) => void;
  onLoadTemplate: (template: Template) => void;
}

type LibraryTab = 'habits' | 'templates';

function getSourceLinks(habit: Habit): Source[] {
  const seen = new Set<string>();
  const links: Source[] = [];
  for (const id of habit.sourceIds) {
    const source = SOURCE_BY_ID[id];
    if (source && !seen.has(shortOrg(source.org))) {
      seen.add(shortOrg(source.org));
      links.push(source);
    }
  }
  return links;
}

function presetLabel(id: Template['preset']): string {
  return PRESETS.find((preset) => preset.id === id)?.label ?? id;
}

export function Library({ addedIds, onToggleHabit, onLoadTemplate }: LibraryProps) {
  const [tab, setTab] = useState<LibraryTab>('habits');
  const [query, setQuery] = useState('');
  const [category, setCategory] = useState('All');
  const [announcement, setAnnouncement] = useState('');
  const deferredQuery = useDeferredValue(query.trim().toLowerCase());

  const categoryOptions = tab === 'habits' ? HABIT_CATEGORIES : TEMPLATE_CATEGORIES;

  const filteredHabits = useMemo(() => {
    return HABITS.filter((habit) => {
      if (category !== 'All' && habit.category !== category) return false;
      if (!deferredQuery) return true;
      const haystack = [
        habit.title,
        habit.category,
        habit.summary,
        habit.whenToUse,
        habit.directive,
        ...habit.sourceIds.map((id) => SOURCE_BY_ID[id]?.org ?? ''),
      ]
        .join(' ')
        .toLowerCase();
      return haystack.includes(deferredQuery);
    });
  }, [category, deferredQuery]);

  const filteredTemplates = useMemo(() => {
    return TEMPLATES.filter((template) => {
      if (category !== 'All' && template.category !== category) return false;
      if (!deferredQuery) return true;
      const haystack = [
        template.title,
        template.category,
        template.blurb,
        template.raw,
        presetLabel(template.preset),
      ]
        .join(' ')
        .toLowerCase();
      return haystack.includes(deferredQuery);
    });
  }, [category, deferredQuery]);

  function switchTab(next: LibraryTab) {
    setTab(next);
    setCategory('All');
  }

  function clearFilters() {
    setQuery('');
    setCategory('All');
  }

  function handleAdd(habit: Habit) {
    const wasAdded = addedIds.includes(habit.id);
    onToggleHabit(habit);
    setAnnouncement(
      wasAdded
        ? `Removed “${habit.title}” from your prompt.`
        : `Added “${habit.title}” to your prompt.`,
    );
  }

  const tabCount = tab === 'habits' ? filteredHabits.length : filteredTemplates.length;
  const totalCount = tab === 'habits' ? HABITS.length : TEMPLATES.length;
  const noun = tab === 'habits' ? (totalCount === 1 ? 'habit' : 'habits') : totalCount === 1 ? 'template' : 'templates';

  return (
    <div className="page library-page">
      <section className="page-head" aria-labelledby="library-heading">
        <div className="page-head-copy">
          <p className="kicker">
            <BookOpen size={15} aria-hidden="true" />
            The Mega Library
          </p>
          <h1 id="library-heading">
            A whole shelf of <span className="head-highlight">prompting know-how.</span>
          </h1>
          <p className="page-lead">
            {HABITS.length} field-tested habits and {TEMPLATES.length} ready-to-adapt templates. Every habit
            points back to a primary source, and you can add it to your prompt with one click.
          </p>
        </div>
        <aside className="field-note">
          <span className="field-note-label">Field note</span>
          <p>
            “A good prompt is a compact spec: outcome, context, constraints, done criteria, tool
            boundaries, and stop conditions.”
          </p>
          <span className="field-note-source">Synthesis of {SOURCES.length} primary sources</span>
        </aside>
      </section>

      <section className="library-shell" aria-label="Library browser">
        <div className="library-toolbar">
          <div className="lib-tabs" role="group" aria-label="Library section">
            <button
              type="button"
              className={tab === 'habits' ? 'is-active' : undefined}
              aria-pressed={tab === 'habits'}
              onClick={() => switchTab('habits')}
            >
              Habits <span className="tab-count">{HABITS.length}</span>
            </button>
            <button
              type="button"
              className={tab === 'templates' ? 'is-active' : undefined}
              aria-pressed={tab === 'templates'}
              onClick={() => switchTab('templates')}
            >
              Templates <span className="tab-count">{TEMPLATES.length}</span>
            </button>
          </div>

          <div className="lib-search">
            <Search size={17} aria-hidden="true" />
            <input
              type="search"
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              placeholder={
                tab === 'habits'
                  ? 'Search habits, keywords, directives…'
                  : 'Search templates, categories, prompts…'
              }
              aria-label="Search the library"
            />
            {query && (
              <button
                type="button"
                className="search-clear"
                onClick={() => setQuery('')}
                aria-label="Clear search"
              >
                <X size={15} aria-hidden="true" />
              </button>
            )}
          </div>

          {addedIds.length > 0 && (
            <a className="btn btn-ink btn-small added-link" href="#forge">
              <Wand2 size={15} aria-hidden="true" />
              Open Forge
              <span className="count-badge">{addedIds.length}</span>
            </a>
          )}
        </div>

        <div className="filter-row" role="group" aria-label="Filter by category">
          {categoryOptions.map((option) => (
            <button
              key={option}
              type="button"
              className={`filter-chip${category === option ? ' is-active' : ''}`}
              aria-pressed={category === option}
              onClick={() => setCategory(option)}
            >
              {option}
            </button>
          ))}
        </div>

        <p className="result-line" role="status" aria-live="polite">
          Showing {tabCount} of {totalCount} {noun}
          {query.trim() ? ` for “${query.trim()}”` : ''}
          {category !== 'All' ? ` in ${category}` : ''}.
        </p>

        {tab === 'habits' ? (
          filteredHabits.length > 0 ? (
            <div className="habit-grid">
              {filteredHabits.map((habit) => {
                const isAdded = addedIds.includes(habit.id);
                const links = getSourceLinks(habit);
                return (
                  <article className="habit-card" key={habit.id}>
                    <div className="habit-top">
                      <span className={`cat-tag cat-${slugify(habit.category)}`}>{habit.category}</span>
                      <button
                        type="button"
                        className={`add-btn${isAdded ? ' is-added' : ''}`}
                        aria-pressed={isAdded}
                        aria-label={
                          isAdded
                            ? `Remove ${habit.title} from your prompt`
                            : `Add ${habit.title} to your prompt`
                        }
                        onClick={() => handleAdd(habit)}
                      >
                        {isAdded ? (
                          <Check size={15} aria-hidden="true" />
                        ) : (
                          <Plus size={15} aria-hidden="true" />
                        )}
                        {isAdded ? 'Added' : 'Add to prompt'}
                      </button>
                    </div>
                    <h3>{habit.title}</h3>
                    <p className="habit-summary">{habit.summary}</p>
                    <p className="habit-when">
                      <strong>Use when:</strong> {habit.whenToUse}
                    </p>
                    <div className="habit-directive">
                      <span>Adds this line</span>
                      <p>{habit.directive}</p>
                    </div>
                    <div className="habit-sources">
                      <span className="sources-label">Sources</span>
                      {links.map((source) => (
                        <a
                          key={source.id}
                          href={source.url}
                          target="_blank"
                          rel="noreferrer"
                          title={`${source.org}: ${source.title}`}
                        >
                          {shortOrg(source.org)}
                          <ExternalLink size={11} aria-hidden="true" />
                        </a>
                      ))}
                    </div>
                  </article>
                );
              })}
            </div>
          ) : (
            <div className="empty-library">
              <div className="empty-mark" aria-hidden="true">
                ?_
              </div>
              <h3>No habits match that search.</h3>
              <p>Try a shorter phrase, a different category, or clear the filters.</p>
              <button type="button" className="btn btn-ink" onClick={clearFilters}>
                Clear filters
              </button>
            </div>
          )
        ) : filteredTemplates.length > 0 ? (
          <div className="template-grid">
            {filteredTemplates.map((template) => (
              <article className="template-card" key={template.id}>
                <div className="template-top">
                  <span className={`cat-tag cat-${slugify(template.category)}`}>{template.category}</span>
                  <span className="preset-tag">{presetLabel(template.preset)} preset</span>
                </div>
                <h3>{template.title}</h3>
                <p className="template-blurb">{template.blurb}</p>
                <pre className="template-raw">{template.raw}</pre>
                <div className="template-foot">
                  <span>{template.raw.split(/\s+/).length} words in, full brief out</span>
                  <button
                    type="button"
                    className="btn btn-ink btn-small"
                    onClick={() => onLoadTemplate(template)}
                  >
                    Use template
                    <ArrowUpRight size={15} aria-hidden="true" />
                  </button>
                </div>
              </article>
            ))}
          </div>
        ) : (
          <div className="empty-library">
            <div className="empty-mark" aria-hidden="true">
              ?_
            </div>
            <h3>No templates match that search.</h3>
            <p>Try a shorter phrase, a different category, or clear the filters.</p>
            <button type="button" className="btn btn-ink" onClick={clearFilters}>
              Clear filters
            </button>
          </div>
        )}
      </section>

      <span className="sr-only" role="status" aria-live="polite">
        {announcement}
      </span>
    </div>
  );
}
