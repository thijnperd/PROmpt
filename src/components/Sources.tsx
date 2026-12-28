import { useDeferredValue, useMemo, useState } from 'react';
import { ArrowUpRight, BookMarked, ExternalLink, Search, X } from 'lucide-react';
import type { Source, SourceCategory } from '../types';
import {
  SOURCES,
  SOURCE_BY_ID,
  SOURCE_CATEGORIES,
  SOURCE_CHECKED,
  shortOrg,
} from '../data/sources';
import { RESEARCH_URL } from '../data/links';
import { slugify } from '../lib/slug';

interface Finding {
  title: string;
  body: string;
  refs: string[];
  wide?: boolean;
}

const FINDINGS: Finding[] = [
  {
    title: 'A prompt is a spec, not a wish.',
    body: 'Across OpenAI, Anthropic, Google, Microsoft, GitHub, and Herbert Walde’s practitioner guide, the same anatomy appears: a direct outcome, the context that cannot be inferred, constraints, an output contract, done criteria, and boundaries or abort conditions. Extra words do not replace a missing decision.',
    refs: ['openai-codex-practices', 'anthropic-claude-code', 'hwalde-prompting-skill'],
    wide: true,
  },
  {
    title: 'Verification is the finish line.',
    body: 'The strongest coding-agent guides define “done” with something external: a passing check, a reproduction, a reviewed diff, or dated sources. Self-review can improve output, but it is not proof. The agent must run the check and report the actual result.',
    refs: ['anthropic-claude-code', 'openai-codex-practices', 'openai-evals', 'madaan-self-refine'],
  },
  {
    title: 'Plan in proportion to the task.',
    body: 'Complex or ambiguous work benefits from a short plan and a few blocking questions. Small, familiar fixes do not. Walde’s two axes — detail and autonomy — are a useful test: give more detail when review is strict and more freedom when the goal and check are clear.',
    refs: ['hwalde-prompting-skill', 'openai-codex-practices', 'google-gemini-agent'],
  },
  {
    title: 'Context is a budget, not a dump.',
    body: 'Anthropic’s context engineering guidance, “Lost in the Middle,” and GitHub’s context docs point the same way: supply what is needed, put critical rules near the start or end, reset stale history, and let subagents return summaries instead of raw noise.',
    refs: ['anthropic-context', 'liu-lost-middle', 'github-context', 'anthropic-subagents'],
  },
  {
    title: 'Subagents need briefs and a responsible lead.',
    body: 'Parallel agents help when work is independent or noisy. Every delegated task still needs an objective, output format, sources or tools, and boundaries. The lead agent must check returned work; otherwise speed just multiplies unverified output.',
    refs: ['anthropic-multiagent', 'anthropic-subagents', 'openai-agents', 'microsoft-orchestration'],
  },
  {
    title: 'Security and truth need controls beyond wording.',
    body: 'Prompt injection research and OWASP’s current LLM Top 10 show why retrieved text and tool output must be treated as untrusted data. Permissions, least privilege, secrets hygiene, and human gates on irreversible actions belong in the system, not only in a sentence.',
    refs: ['greshake-injection', 'anthropic-jailbreaks', 'owasp-llm-top10-2026', 'nist-genai-profile'],
  },
  {
    title: 'Measure the effect, not the feeling.',
    body: 'METR’s 2025 trial found experienced developers were slower with early-2025 AI tools while believing they were faster. Its 2026 update suggests later tools likely helped, but selection effects and wide intervals leave the size uncertain. Keep evals, compare before and after, and treat vendor guidance as model-specific.',
    refs: ['metr-2025', 'metr-update-2026', 'openai-evals', 'prompt-report'],
  },
];

interface FindingRef extends Source {
  label: string;
}

function getFindingRefs(ids: string[]): FindingRef[] {
  const seen = new Set<string>();
  const result: FindingRef[] = [];
  for (const id of ids) {
    const source = SOURCE_BY_ID[id];
    if (!source) continue;
    const label = shortOrg(source.org);
    if (seen.has(label)) continue;
    seen.add(label);
    result.push({ ...source, label });
  }
  return result;
}

export function SourcesView() {
  const [query, setQuery] = useState('');
  const [category, setCategory] = useState<'All' | SourceCategory>('All');
  const deferredQuery = useDeferredValue(query.trim().toLowerCase());

  const filteredSources = useMemo(() => {
    return SOURCES.filter((source) => {
      if (category !== 'All' && source.category !== category) return false;
      if (!deferredQuery) return true;
      const haystack = [source.title, source.org, source.year, source.category, source.summary, source.takeaway]
        .join(' ')
        .toLowerCase();
      return haystack.includes(deferredQuery);
    });
  }, [category, deferredQuery]);

  function clearFilters() {
    setQuery('');
    setCategory('All');
  }

  return (
    <div className="page sources-page">
      <section className="page-head" aria-labelledby="sources-heading">
        <div className="page-head-copy">
          <p className="kicker">
            <BookMarked size={15} aria-hidden="true" />
            The evidence
          </p>
          <h1 id="sources-heading">
            What the research <span className="head-highlight">actually says.</span>
          </h1>
          <p className="page-lead">
            Every rule in the forge comes from somewhere. Here are {SOURCES.length} primary and
            authoritative sources on prompting, agents, coding workflows, and safety — checked{' '}
            {SOURCE_CHECKED}.
          </p>
        </div>
        <aside className="field-note field-note-blue">
          <span className="field-note-label">Bottom line</span>
          <p>
            “Good agent prompts are compact specifications backed by verification. The prompt sets the
            target; tests, sources, and stop rules prove you reached it.”
          </p>
          <span className="field-note-source">Synthesis · {SOURCES.length} sources</span>
        </aside>
      </section>

      <section className="synthesis" aria-labelledby="synthesis-heading">
        <div className="synthesis-head">
          <div>
            <h2 id="synthesis-heading">Seven things the sources agree on</h2>
            <p>
              The short version. The full method, findings, and caveats live in{' '}
              <a href={RESEARCH_URL} target="_blank" rel="noreferrer">
                the research notes
              </a>
              .
            </p>
          </div>
          <a className="btn btn-ink btn-small" href={RESEARCH_URL} target="_blank" rel="noreferrer">
            Read RESEARCH.md
            <ArrowUpRight size={15} aria-hidden="true" />
          </a>
        </div>

        <div className="synthesis-grid">
          {FINDINGS.map((finding) => (
            <article className={`finding${finding.wide ? ' is-wide' : ''}`} key={finding.title}>
              <h3>{finding.title}</h3>
              <p>{finding.body}</p>
              <div className="finding-refs">
                {getFindingRefs(finding.refs).map((source) => (
                  <a
                    key={source.id}
                    href={source.url}
                    target="_blank"
                    rel="noreferrer"
                    title={`${source.org}: ${source.title}`}
                  >
                    {source.label}
                    <ExternalLink size={11} aria-hidden="true" />
                  </a>
                ))}
              </div>
            </article>
          ))}
        </div>
      </section>

      <section className="source-browser" aria-labelledby="browser-heading">
        <div className="source-browser-head">
          <div>
            <h2 id="browser-heading">Source library</h2>
            <p>Official docs, engineering write-ups, papers, standards, and practitioner guidance.</p>
          </div>
          <div className="lib-search">
            <Search size={17} aria-hidden="true" />
            <input
              type="search"
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              placeholder="Search titles, organizations, ideas…"
              aria-label="Search sources"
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
        </div>

        <div className="filter-row" role="group" aria-label="Filter sources by type">
          {SOURCE_CATEGORIES.map((option) => (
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
          Showing {filteredSources.length} of {SOURCES.length} sources
          {query.trim() ? ` for “${query.trim()}”` : ''}
          {category !== 'All' ? ` in ${category}` : ''}.
        </p>

        {filteredSources.length > 0 ? (
          <ol className="source-list">
            {filteredSources.map((source) => (
              <li className="source-row" key={source.id}>
                <div className="source-row-head">
                  <span className="source-org">{source.org}</span>
                  <span className="source-year">{source.year}</span>
                  <span className={`cat-tag cat-${slugify(source.category)}`}>{source.category}</span>
                </div>
                <h3>
                  <a href={source.url} target="_blank" rel="noreferrer">
                    {source.title}
                    <ExternalLink size={14} aria-hidden="true" />
                  </a>
                </h3>
                <p className="source-takeaway">{source.takeaway}</p>
                <p className="source-summary">{source.summary}</p>
              </li>
            ))}
          </ol>
        ) : (
          <div className="empty-library">
            <div className="empty-mark" aria-hidden="true">
              ?_
            </div>
            <h3>No sources match that search.</h3>
            <p>Try a shorter phrase, a different type, or clear the filters.</p>
            <button type="button" className="btn btn-ink" onClick={clearFilters}>
              Clear filters
            </button>
          </div>
        )}
      </section>

      <details className="method-note">
        <summary>How this library was researched</summary>
        <div className="method-body">
          <p>
            Sources were chosen for authority, not volume: official vendor documentation, first-party
            engineering write-ups, widely cited papers, standards bodies, and one practitioner guide —
            Herbert Walde’s prompting skill, used under CC BY 4.0. Living documentation was checked in{' '}
            {SOURCE_CHECKED}; papers are dated by publication.
          </p>
          <p>
            Vendor documents change without notice and are often model-specific. None of these sources
            proves that a given prompting technique will help your exact task. Test it on your own work.
            METR’s 2026 update is included because it revises the picture from its 2025 study, not because
            it settles the question.
          </p>
        </div>
      </details>
    </div>
  );
}
