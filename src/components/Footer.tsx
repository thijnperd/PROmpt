import { ArrowUpRight } from 'lucide-react';
import { ASIRI_URL, PROMPTING_SKILL_URL, RESEARCH_URL } from '../data/links';

export function Footer() {
  return (
    <footer className="site-footer">
      <div className="footer-inner">
        <div className="footer-brand">
          <a className="brand brand-light" href="#forge" aria-label="PROmpt home">
            <span className="brand-mark" aria-hidden="true">
              <span>&gt;</span>
              <i>_</i>
            </span>
            <span className="brand-name">PROmpt</span>
          </a>
          <p>Rough asks in. Precision briefs out. Runs in your browser; your prompts stay on this device.</p>
        </div>

        <nav className="footer-links" aria-label="Footer">
          <a href="#forge">Forge</a>
          <a href="#library">Mega Library</a>
          <a href="#sources">Sources</a>
          <a href={RESEARCH_URL} target="_blank" rel="noreferrer">
            Research notes <ArrowUpRight size={13} aria-hidden="true" />
          </a>
        </nav>

        <p className="footer-fine">
          Sources checked December 2026. Vendor guidance changes; verify current docs for your model and tools.
          Prompting-skill ideas adapted from{' '}
          <a href={PROMPTING_SKILL_URL} target="_blank" rel="noreferrer">
            Herbert Walde’s prompting skill
          </a>{' '}
          under{' '}
          <a href={`${PROMPTING_SKILL_URL}/blob/main/LICENSE`} target="_blank" rel="noreferrer">
            CC BY 4.0
          </a>
          . Changes were made. Interface inspired by the widget studies of{' '}
          <a href={ASIRI_URL} target="_blank" rel="noreferrer">
            Ibrahim Asiri
          </a>
          .
        </p>
      </div>
    </footer>
  );
}
