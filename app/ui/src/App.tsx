import { invoke } from '@tauri-apps/api/core';
import { open as chooseFile } from '@tauri-apps/plugin-dialog';
import { useCallback, useEffect, useRef, useState } from 'react';
import logo from './assets/Prism-Reliability.svg';
import { Results } from './Results';
import { columnsFrom, rolesOf } from './roles';
import { Setup, type Choices } from './Setup';
import type { Mapping, Opened, Outcome } from './types';
import { leading } from './words';

const DEFAULTS = { confidence: 0.95, replications: 10000, seed: 20261226, high_agreement: 0.8, low_coefficient: 0.6 };

/** The choices as the program needs them, or what is still to be chosen. */
function mappingFrom(c: Choices, file: Opened): Mapping | string {
  const columns = file.kind === 'table' ? columnsFrom(c.roles, c.shape) : { layout: { kind: 'matrix' as const, coders: [] }, unit: null, text: null };
  if (typeof columns === 'string') return columns;
  const missing = c.missing.split(',').map((m) => m.trim()).filter(Boolean);
  return { ...columns, missing, measurement: c.level, categories: c.level === 'ordinal' ? c.categories : null, settings: c.settings };
}

export function App() {
  const [file, setFile] = useState<Opened | null>(null);
  const [choices, setChoices] = useState<Choices | null>(null);
  const [outcome, setOutcome] = useState<{ result: Outcome; from: string } | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const heading = useRef<HTMLHeadingElement>(null);

  const load = useCallback(async (path: string, sheet: string | null = null) => {
    setError(null);
    try {
      const f = await invoke<Opened>('open_file', { path, sheet });
      setFile(f);
      setOutcome(null);
      const common = { described: true, lead: 'krippendorff_alpha' as const };
      setChoices(
        f.kind === 'table'
          ? { ...common, shape: f.suggestion.layout.kind, roles: rolesOf(f.suggestion, f.columns.length), missing: f.suggestion.missing.join(', '), level: f.suggestion.measurement, categories: null, settings: f.suggestion.settings }
          : { ...common, shape: 'matrix', roles: [], missing: '', level: f.measurement, categories: f.categories, settings: { ...DEFAULTS, ...f.settings } },
      );
    } catch (e) {
      setError(String(e));
    }
  }, []);

  const choose = useCallback(async () => {
    const path = await chooseFile({ title: 'Open coded data', multiple: false, filters: [{ name: 'Coded data', extensions: ['csv', 'tsv', 'txt', 'xlsx', 'xlsm', 'json'] }] });
    if (path) await load(path);
  }, [load]);

  useEffect(() => {
    invoke<string | null>('started_with').then((p) => {
      if (p) void load(p);
    });
  }, [load]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === 'o') {
        e.preventDefault();
        void choose();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [choose]);

  const mapping = file && choices ? mappingFrom(choices, file) : null;
  const key = JSON.stringify(mapping);

  const calculate = async () => {
    if (!mapping || typeof mapping === 'string') return;
    setBusy(true);
    setError(null);
    try {
      const result = await invoke<Outcome>('run', { ask: { mapping } });
      setOutcome({ result, from: key });
      const options = leading(result.report.measurement, result.report.coders.length);
      setChoices((c) => c && { ...c, lead: options.includes(c.lead) ? c.lead : options[0] });
      requestAnimationFrame(() => heading.current?.focus());
    } catch (e) {
      setOutcome(null);
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  // Categories to put in order, for an ordinal scale. Asked for again when the columns or missing codes change.
  const scaleKey = choices?.level === 'ordinal' && mapping && typeof mapping !== 'string' ? JSON.stringify([mapping.layout, mapping.missing]) : null;
  useEffect(() => {
    if (!scaleKey || !mapping || typeof mapping === 'string') return;
    let current = true;
    invoke<string[]>('found_categories', { ask: { mapping } })
      .then((found) => {
        if (!current) return;
        // An order already set is kept, with new categories at the end. Ones no longer in the data stay: a scale may
        // have a category nobody used, and the user can remove it.
        setChoices((c) => c && { ...c, found, categories: c.categories ? [...c.categories, ...found.filter((f) => !c.categories!.includes(f))] : found });
      })
      .catch((e) => current && setError(String(e)));
    return () => {
      current = false;
    };
    // The mapping's other parts do not change which categories there are.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [scaleKey, file]);

  return (
    <div className="app">
      <header className="top">
        <img src={logo} alt="" />
        <h1>Prism Reliability</h1>
        {file && <span className="file">{file.name}</span>}
        <button type="button" className="btn light" onClick={choose} aria-keyshortcuts="Control+O">
          Open data…
        </button>
      </header>
      {error && (
        <div className="error" role="alert">
          {error}
        </div>
      )}
      {!file || !choices ? (
        <main className="welcome">
          <h2>Measure agreement between raters</h2>
          <p>Open a CSV or Excel file of ratings to see how well your coders agree and where they differ.</p>
          <button type="button" className="btn primary" onClick={choose}>
            Open data…
          </button>
          <p className="hint">Two layouts work: one row per unit with a column for each coder, or one row for each unit and coder. Your data stays on this computer.</p>
        </main>
      ) : (
        <div className="work">
          <Setup
            file={file}
            choices={choices}
            problem={typeof mapping === 'string' ? mapping : null}
            busy={busy}
            onChange={(change) => setChoices((c) => c && { ...c, ...change })}
            onSheet={(s) => file.kind === 'table' && load(file.path, s)}
            onCalculate={calculate}
          />
          <main className="results" aria-busy={busy}>
            {outcome ? (
              <Results
                key={outcome.from}
                outcome={outcome.result}
                settings={(JSON.parse(outcome.from) as Mapping).settings}
                stale={outcome.from !== key}
                lead={choices.lead}
                described={choices.described}
                heading={heading}
                onChange={(change) => setChoices((c) => c && { ...c, ...change })}
              />
            ) : (
              <p className="empty">{busy ? 'Calculating…' : 'Check the setup, then choose Calculate agreement.'}</p>
            )}
          </main>
        </div>
      )}
    </div>
  );
}

