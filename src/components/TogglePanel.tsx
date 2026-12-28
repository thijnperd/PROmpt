import {
  BookOpen,
  ClipboardCheck,
  FlaskConical,
  FolderOpen,
  GitCommit,
  ListChecks,
  Lock,
  MessageCircleQuestion,
  ScanSearch,
  Search,
  ShieldCheck,
  Timer,
  Upload,
  Users,
  X,
  type LucideIcon,
} from 'lucide-react';
import type { CustomDirective, PresetId, ToggleId, Toggles } from '../types';
import { LOCKED_CONTROLS, PRESETS, TOGGLE_DEFS, TOGGLE_GROUPS, TOGGLE_IDS } from '../data/toggles';

const TOGGLE_ICONS: Record<ToggleId, LucideIcon> = {
  research: Search,
  plan: ListChecks,
  questions: MessageCircleQuestion,
  explore: FolderOpen,
  subagents: Users,
  tdd: FlaskConical,
  docs: BookOpen,
  security: ShieldCheck,
  selfReview: ScanSearch,
  report: ClipboardCheck,
  budget: Timer,
  commit: GitCommit,
  push: Upload,
};

interface TogglePanelProps {
  toggles: Toggles;
  activePreset: PresetId | 'custom';
  customDirectives: CustomDirective[];
  onToggle: (id: ToggleId, value: boolean) => void;
  onPreset: (id: PresetId) => void;
  onRemoveDirective: (id: string) => void;
  onClearDirectives: () => void;
}

export function TogglePanel({
  toggles,
  activePreset,
  customDirectives,
  onToggle,
  onPreset,
  onRemoveDirective,
  onClearDirectives,
}: TogglePanelProps) {
  const onCount = TOGGLE_IDS.filter((id) => toggles[id]).length;
  const activePresetInfo = PRESETS.find((preset) => preset.id === activePreset);
  const presetNote = activePresetInfo
    ? `${activePresetInfo.label}: ${activePresetInfo.blurb}`
    : `Custom mix: ${onCount} of ${TOGGLE_IDS.length} switches on. Tune it however you like.`;

  return (
    <section className="controls-panel" aria-labelledby="controls-heading">
      <div className="controls-head">
        <div>
          <h2 id="controls-heading">Agent controls</h2>
          <p>Flip what you want the AI to do. The prompt rewrites itself.</p>
        </div>
        <span className="controls-count">
          {onCount} of {TOGGLE_IDS.length} on
        </span>
      </div>

      <div className="preset-block">
        <div className="preset-row" role="group" aria-label="Prompt recipes">
          {PRESETS.map((preset) => (
            <button
              key={preset.id}
              type="button"
              className={`preset-btn${activePreset === preset.id ? ' is-active' : ''}`}
              aria-pressed={activePreset === preset.id}
              onClick={() => onPreset(preset.id)}
            >
              {preset.label}
            </button>
          ))}
        </div>
        <p className="preset-note" aria-live="polite">
          {presetNote}
        </p>
      </div>

      {customDirectives.length > 0 && (
        <div className="directive-tray">
          <div className="directive-tray-head">
            <span>From the Mega Library</span>
            <button type="button" className="text-btn" onClick={onClearDirectives}>
              Clear all
            </button>
          </div>
          <ul className="directive-chips" aria-label="Extra directives from the library">
            {customDirectives.map((directive) => (
              <li key={directive.id}>
                <span>{directive.title}</span>
                <button
                  type="button"
                  onClick={() => onRemoveDirective(directive.id)}
                  aria-label={`Remove ${directive.title} from the prompt`}
                >
                  <X size={13} aria-hidden="true" />
                </button>
              </li>
            ))}
          </ul>
        </div>
      )}

      <div className="toggle-groups">
        {TOGGLE_GROUPS.map((group) => (
          <section className="toggle-group" key={group.id} aria-labelledby={`group-${group.id}`}>
            <div className="toggle-group-head">
              <span className={`group-dot group-dot-${group.id}`} aria-hidden="true" />
              <div>
                <h3 id={`group-${group.id}`}>{group.title}</h3>
                <p>{group.blurb}</p>
              </div>
            </div>
            <div className="toggle-list">
              {TOGGLE_DEFS.filter((toggle) => toggle.group === group.id).map((toggle) => {
                const on = toggles[toggle.id];
                const lockedByPush = toggle.id === 'commit' && toggles.push;
                const Icon = TOGGLE_ICONS[toggle.id];
                return (
                  <button
                    key={toggle.id}
                    type="button"
                    role="switch"
                    aria-checked={on}
                    disabled={lockedByPush}
                    className={`toggle-row${on ? ' is-on' : ''}${lockedByPush ? ' is-locked' : ''}`}
                    onClick={() => onToggle(toggle.id, !on)}
                    title={
                      lockedByPush
                        ? 'Commit is included while Push to main is on. Turn off Push to main to change it.'
                        : undefined
                    }
                  >
                    <span className="toggle-icon" aria-hidden="true">
                      <Icon size={16} />
                    </span>
                    <span className="toggle-copy">
                      <span className="toggle-label">{toggle.label}</span>
                      <span className="toggle-desc">
                        {lockedByPush
                          ? 'Included while Push to main is on. Turn that off to change this.'
                          : toggle.description}
                      </span>
                    </span>
                    <span className="switch" aria-hidden="true">
                      <span className="switch-knob" />
                    </span>
                  </button>
                );
              })}
            </div>
          </section>
        ))}
      </div>

      <div className="always-on">
        <div className="always-on-title">
          <Lock size={14} aria-hidden="true" />
          <span>Always on</span>
        </div>
        <ul>
          {LOCKED_CONTROLS.map((item) => (
            <li key={item.title}>
              <strong>{item.title}</strong>
              <span>{item.detail}</span>
            </li>
          ))}
        </ul>
      </div>

      <span className="sr-only" aria-live="polite">
        {onCount} of {TOGGLE_IDS.length} controls on. {activePresetInfo ? activePresetInfo.label : 'Custom'} recipe.
      </span>
    </section>
  );
}
