import { useEffect, useRef, useState, type ReactNode } from 'react';
import {
  ArrowUp,
  CalendarDays,
  Check,
  ChevronDown,
  Copy,
  Download,
  Info,
  Sparkles,
  Trash2,
  Wand2,
} from 'lucide-react';
import type {
  CustomDirective,
  ForgedPrompt,
  PresetId,
  PromptSection,
  ToggleId,
  Toggles,
} from '../types';
import {
  formatDayNumber,
  formatLongDate,
  formatMonthYear,
  formatWeekday,
} from '../lib/forge';
import { SAMPLE_PROMPTS } from '../data/samples';
import { TogglePanel } from './TogglePanel';

interface ForgeProps {
  rawPrompt: string;
  onRawChange: (value: string) => void;
  toggles: Toggles;
  activePreset: PresetId | 'custom';
  customDirectives: CustomDirective[];
  onToggle: (id: ToggleId, value: boolean) => void;
  onPreset: (id: PresetId) => void;
  onRemoveDirective: (id: string) => void;
  onClearDirectives: () => void;
  forged: ForgedPrompt | null;
  issue: string | null;
  today: Date;
}

async function writeClipboard(text: string): Promise<boolean> {
  try {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(text);
      return true;
    }
  } catch {
    // Permission denied or insecure context. Try the legacy path below.
  }
  try {
    const area = document.createElement('textarea');
    area.value = text;
    area.setAttribute('readonly', '');
    area.style.position = 'fixed';
    area.style.top = '-1000px';
    area.style.opacity = '0';
    document.body.appendChild(area);
    area.select();
    const ok = document.execCommand('copy');
    document.body.removeChild(area);
    return ok;
  } catch {
    return false;
  }
}

function PromptBody({ body }: { body: string }) {
  const blocks: ReactNode[] = [];
  let bullets: string[] = [];
  let numbers: string[] = [];
  let requestLines: string[] | null = null;

  const flushLists = (key: string) => {
    if (bullets.length > 0) {
      blocks.push(
        <ul key={`ul-${key}`}>
          {bullets.map((item, index) => (
            <li key={index}>{item}</li>
          ))}
        </ul>,
      );
      bullets = [];
    }
    if (numbers.length > 0) {
      blocks.push(
        <ol key={`ol-${key}`}>
          {numbers.map((item, index) => (
            <li key={index}>{item}</li>
          ))}
        </ol>,
      );
      numbers = [];
    }
  };

  body.split('\n').forEach((line, index) => {
    if (requestLines) {
      if (line === '</request>') {
        blocks.push(
          <pre key={`request-${index}`} className="request-block">
            {requestLines.join('\n')}
          </pre>,
        );
        requestLines = null;
      } else {
        requestLines.push(line);
      }
      return;
    }

    if (line === '<request>') {
      flushLists(String(index));
      requestLines = [];
      return;
    }

    if (line.startsWith('- ')) {
      if (numbers.length > 0) flushLists(String(index));
      bullets.push(line.slice(2));
      return;
    }

    const numbered = line.match(/^\d+\.\s+(.*)$/);
    if (numbered) {
      if (bullets.length > 0) flushLists(String(index));
      numbers.push(numbered[1]);
      return;
    }

    flushLists(String(index));
    if (line.trim()) {
      blocks.push(<p key={`p-${index}`}>{line}</p>);
    }
  });

  flushLists('end');
  if (requestLines) {
    const trailing = requestLines as string[];
    blocks.push(
      <pre key="request-open" className="request-block">
        {trailing.join('\n')}
      </pre>,
    );
  }

  return <>{blocks}</>;
}

function PromptSectionBlock({ section }: { section: PromptSection }) {
  return (
    <section className="prompt-section">
      <h3>{section.title}</h3>
      <div className="prompt-section-body">
        <PromptBody body={section.body} />
      </div>
    </section>
  );
}

export function Forge({
  rawPrompt,
  onRawChange,
  toggles,
  activePreset,
  customDirectives,
  onToggle,
  onPreset,
  onRemoveDirective,
  onClearDirectives,
  forged,
  issue,
  today,
}: ForgeProps) {
  const [copyState, setCopyState] = useState<'idle' | 'copied' | 'failed'>('idle');
  const copyTimer = useRef<number | null>(null);
  const outputRef = useRef<HTMLElement>(null);
  const textareaRef = useRef<HTMLTextAreaElement>(null);

  useEffect(() => {
    return () => {
      if (copyTimer.current) window.clearTimeout(copyTimer.current);
    };
  }, []);

  async function copyPrompt() {
    if (!forged) return;
    const ok = await writeClipboard(forged.text);
    setCopyState(ok ? 'copied' : 'failed');
    if (copyTimer.current) window.clearTimeout(copyTimer.current);
    copyTimer.current = window.setTimeout(() => setCopyState('idle'), 2200);
  }

  function downloadPrompt() {
    if (!forged) return;
    const blob = new Blob([`${forged.text}\n`], { type: 'text/markdown;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = `prompt-${forged.isoDate}.md`;
    document.body.appendChild(link);
    link.click();
    link.remove();
    URL.revokeObjectURL(url);
  }

  function clearPrompt() {
    onRawChange('');
    setCopyState('idle');
    textareaRef.current?.focus();
  }

  function pickSample(text: string) {
    onRawChange(text);
    setCopyState('idle');
  }

  function previewOutput() {
    outputRef.current?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }

  const copyLabel = copyState === 'copied' ? 'Copied' : 'Copy prompt';

  return (
    <div className="forge-page">
      <section className="hero" aria-labelledby="hero-heading">
        <div className="hero-copy">
          <p className="hero-kicker">
            <Sparkles size={15} aria-hidden="true" />
            Research-backed prompt workshop
          </p>
          <h1 id="hero-heading">
            Make the ask <br />
            <span className="hero-highlight">impossible to misread.</span>
          </h1>
          <p className="hero-lead">
            Paste the prompt you would actually type. Switch on what the AI may do. Get a dated,
            sourced, ready-to-run brief in seconds. No account, no API key.
          </p>
        </div>

        <aside className="date-card" aria-label={`Today is ${formatLongDate(today)}`}>
          <div className="date-card-head">
            <span>Fresh for today</span>
            <CalendarDays size={18} aria-hidden="true" />
          </div>
          <div className="date-card-body">
            <span className="date-card-day">{formatDayNumber(today)}</span>
            <div className="date-card-when">
              <span className="date-card-weekday">{formatWeekday(today)}</span>
              <span className="date-card-month">{formatMonthYear(today)}</span>
            </div>
          </div>
          <div className="date-scale" aria-hidden="true">
            {Array.from({ length: 31 }, (_, index) => (
              <i key={index} className={index + 1 === today.getDate() ? 'is-today' : undefined} />
            ))}
          </div>
          <p className="date-card-note">Every prompt is stamped with this date and a freshness rule.</p>
        </aside>
      </section>

      <div className="forge-grid">
        <section className="raw-panel" aria-labelledby="raw-heading">
          <div className="raw-head">
            <div>
              <h2 id="raw-heading">Your rough prompt</h2>
              <p>Paste it as you would type it. Typos welcome.</p>
            </div>
            <span className="live-tag">
              <span className="live-dot" aria-hidden="true" />
              Live
            </span>
          </div>

          <label className="sr-only" htmlFor="raw-prompt">
            Your rough prompt
          </label>
          <textarea
            id="raw-prompt"
            ref={textareaRef}
            className="raw-textarea"
            value={rawPrompt}
            onChange={(event) => onRawChange(event.target.value)}
            placeholder="make me a website for my bakery that looks good and works on phones"
            spellCheck="true"
            autoCapitalize="sentences"
          />

          <div className="raw-meta">
            <span>{rawPrompt.length.toLocaleString()} characters</span>
            {rawPrompt.length > 0 && (
              <button type="button" className="text-btn" onClick={clearPrompt}>
                <Trash2 size={14} aria-hidden="true" />
                Clear
              </button>
            )}
          </div>

          <div className="slash-hint">
            <Info size={15} aria-hidden="true" />
            <span>
              Type <code>/research</code> before a topic to force a research brief.{' '}
              <code>/fix</code>, <code>/review</code>, <code>/write</code>, and <code>/build</code>{' '}
              work too.
            </span>
          </div>

          <div className="samples">
            <span className="samples-label">Try a rough ask</span>
            <div className="sample-chips">
              {SAMPLE_PROMPTS.map((sample) => (
                <button
                  key={sample.label}
                  type="button"
                  className={`sample-chip${rawPrompt === sample.text ? ' is-current' : ''}`}
                  onClick={() => pickSample(sample.text)}
                >
                  {sample.label}
                </button>
              ))}
            </div>
          </div>
        </section>

        <section
          className={`output-panel${forged ? '' : ' is-empty'}`}
          aria-labelledby="output-heading"
          id="forged-output"
          ref={outputRef}
        >
          <div className="output-head">
            <div className="output-title">
              <h2 id="output-heading">Forged prompt</h2>
              {forged && (
                <span className="dated-badge">
                  <CalendarDays size={13} aria-hidden="true" />
                  Dated {forged.dateLabel}
                </span>
              )}
            </div>
            {forged && (
              <div className="output-actions">
                <button
                  type="button"
                  className={`copy-btn${copyState === 'copied' ? ' is-copied' : ''}`}
                  onClick={copyPrompt}
                >
                  {copyState === 'copied' ? (
                    <Check size={16} aria-hidden="true" />
                  ) : (
                    <Copy size={16} aria-hidden="true" />
                  )}
                  {copyLabel}
                </button>
                <button
                  type="button"
                  className="icon-btn icon-btn-dark"
                  onClick={downloadPrompt}
                  aria-label="Download forged prompt as Markdown"
                  title="Download as .md"
                >
                  <Download size={17} aria-hidden="true" />
                </button>
              </div>
            )}
          </div>

          {forged ? (
            <>
              <div className="output-stats">
                <span className="stat-pill">{forged.intentLabel}</span>
                <span className="stat-item" title="Heuristic coverage of ten prompt ingredients">
                  Coverage <strong>{forged.rawScore}</strong>
                  <span className="stat-arrow" aria-hidden="true">
                    →
                  </span>
                  <strong className="stat-good">{forged.score}</strong>
                  <span className="stat-den">/10</span>
                </span>
                <span className="stat-item">~{forged.tokens} tokens</span>
                <span className="stat-item">{forged.words} words</span>
              </div>

              <div className="output-scroll" tabIndex={0} aria-label="Forged prompt text">
                <div className="prompt-render">
                  {forged.sections.map((section) => (
                    <PromptSectionBlock key={section.title} section={section} />
                  ))}
                </div>
              </div>

              {copyState === 'failed' && (
                <p className="copy-error" role="alert">
                  Clipboard access was blocked. Select the prompt text above and copy it manually.
                </p>
              )}

              <details className="upgrade-log">
                <summary>
                  <span className="upgrade-summary-left">
                    <Wand2 size={15} aria-hidden="true" />
                    Why this is stronger
                  </span>
                  <span className="upgrade-summary-right">
                    {forged.upgrades.length} upgrades
                    <ChevronDown size={15} className="chevron" aria-hidden="true" />
                  </span>
                </summary>
                <ul>
                  {forged.upgrades.map((upgrade) => (
                    <li key={upgrade}>{upgrade}</li>
                  ))}
                </ul>
              </details>
            </>
          ) : (
            <div className="output-empty">
              <div className="empty-mark" aria-hidden="true">
                &gt;_
              </div>
              {issue ? (
                <>
                  <h3>One detail is missing.</h3>
                  <p role="status">{issue}</p>
                </>
              ) : (
                <>
                  <h3>Your forged prompt lands here.</h3>
                  <p>
                    Paste a rough ask on the left. PROmpt adds today’s date, an intent lens,
                    acceptance checks, guardrails, and whichever agent controls you switch on.
                  </p>
                </>
              )}
              <ul className="empty-list">
                <li>Date-stamped and freshness-safe</li>
                <li>Scoped to the kind of task</li>
                <li>Ready to paste into any AI agent</li>
              </ul>
            </div>
          )}
        </section>

        <div className="controls-slot">
          <TogglePanel
            toggles={toggles}
            activePreset={activePreset}
            customDirectives={customDirectives}
            onToggle={onToggle}
            onPreset={onPreset}
            onRemoveDirective={onRemoveDirective}
            onClearDirectives={onClearDirectives}
          />
        </div>
      </div>

      <div className="mobile-dock">
        <div className="dock-meta">
          {forged ? (
            <>
              <strong>{forged.words} words</strong>
              <span>
                ~{forged.tokens} tokens · {forged.intentLabel}
              </span>
            </>
          ) : (
            <span>No prompt yet</span>
          )}
        </div>
        <div className="dock-actions">
          <button
            type="button"
            className="dock-btn dock-btn-ghost"
            onClick={previewOutput}
            disabled={!forged}
          >
            <ArrowUp size={15} aria-hidden="true" />
            Preview
          </button>
          <button
            type="button"
            className={`dock-btn dock-btn-primary${copyState === 'copied' ? ' is-copied' : ''}`}
            onClick={copyPrompt}
            disabled={!forged}
          >
            {copyState === 'copied' ? (
              <Check size={16} aria-hidden="true" />
            ) : (
              <Copy size={16} aria-hidden="true" />
            )}
            {copyLabel}
          </button>
        </div>
      </div>

      <span className="sr-only" role="status" aria-live="polite">
        {copyState === 'copied'
          ? 'Prompt copied to clipboard.'
          : copyState === 'failed'
            ? 'Copy failed. Select the prompt text and copy it manually.'
            : ''}
      </span>
    </div>
  );
}
