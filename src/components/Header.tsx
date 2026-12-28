import { CalendarDays } from 'lucide-react';
import type { View } from '../types';
import { formatShortDate } from '../lib/forge';

const NAV_ITEMS: Array<{ id: View; label: string }> = [
  { id: 'forge', label: 'Forge' },
  { id: 'library', label: 'Mega Library' },
  { id: 'sources', label: 'Sources' },
];

export function Header({ view, today }: { view: View; today: Date }) {
  return (
    <header className="topbar">
      <div className="topbar-inner">
        <a className="brand" href="#forge" aria-label="PROmpt home">
          <span className="brand-mark" aria-hidden="true">
            <span>&gt;</span>
            <i>_</i>
          </span>
          <span className="brand-name">PROmpt</span>
        </a>

        <nav className="main-nav" aria-label="Primary">
          {NAV_ITEMS.map((item) => (
            <a
              key={item.id}
              href={`#${item.id}`}
              className={view === item.id ? 'is-active' : undefined}
              aria-current={view === item.id ? 'page' : undefined}
            >
              {item.label}
            </a>
          ))}
        </nav>

        <div className="topbar-meta">
          <span className="date-chip">
            <CalendarDays size={15} aria-hidden="true" />
            Fresh for {formatShortDate(today)}
          </span>
        </div>
      </div>
    </header>
  );
}
