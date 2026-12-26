import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { open as chooseFile, save as chooseWhere } from '@tauri-apps/plugin-dialog';
import { useCallback, useEffect, useRef, useState } from 'react';
import logo from './assets/Prism-Reliability.svg';
import { Plan } from './Plan';
import { Results } from './Results';
import { columnsFrom, rolesOf } from './roles';
import { Setup, type Choices } from './Setup';
import type { Found, Mapping, Opened, Outcome, Resolution } from './types';
import { leading, sharesIn } from './words';

const DEFAULTS = { confidence: 0.95, replications: 10000, seed: 20261226, high_agreement: 0.8, low_coefficient: 0.6 };

/** The choices as the program needs them, or what is still to be chosen. */
function mappingFrom(c: Choices, file: Opened): Mapping | string {
  const columns = file.kind === 'table' ? columnsFrom(c.roles, c.shape, c.overlapping) : { layout: { kind: 'matrix' as const, coders: [] }, unit: null, text: null, agreed: null, reason: null };
  if (typeof columns === 'string') return columns;
  const missing = c.missing.split(',').map((m) => m.trim()).filter(Boolean);
  const several = c.level === 'nominal' ? c.several : null;
  return { ...columns, several, leave_out: c.leaveOut, missing, measurement: c.level, categories: !several && (c.level === 'ordinal' || c.level === 'nominal') ? c.categories : null, settings: c.settings };
}

export function App() {
  const [file, setFile] = useState<Opened | null>(null);
  const [choices, setChoices] = useState<Choices | null>(null);
  const [outcome, setOutcome] = useState<{ result: Outcome; from: string } | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const heading = useRef<HTMLHeadingElement>(null);
  const [view, setView] = useState<'agreement' | 'plan'>('agreement');
  // Agreed codes entered since the file was opened, by the unit's place and name, so they outlast a new calculation.
  const [decided, setDecided] = useState<Record<string, Resolution>>({});
  const [unsaved, setUnsaved] = useState(false);
  const [saved, setSaved] = useState('');
  /** What waits while the user settles unsaved codes. */
  const [leaving, setLeaving] = useState<(() => void) | null>(null);
  const dirty = useRef(false);
  dirty.current = unsaved;
  const settle = useCallback((then: () => void) => (dirty.current ? setLeaving(() => then) : then()), []);

  const load = useCallback(async (path: string, sheet: string | null = null) => {
    setError(null);
    try {
      const f = await invoke<Opened>('open_file', { path, sheet });
      setFile(f);
      setOutcome(null);
      setDecided({});
      setUnsaved(false);
      setSaved('');
      setView('agreement');
      const common = { described: true, lead: 'krippendorff_alpha' as const, coders: [] };
      setChoices(
        f.kind === 'table'
          ? { ...common, overlapping: f.suggestion.layout.kind === 'prism_qda' && f.suggestion.layout.overlapping, several: f.suggestion.several, leaveOut: f.suggestion.leave_out, shape: f.suggestion.layout.kind, roles: rolesOf(f.suggestion, f.columns.length), missing: f.suggestion.missing.join(', '), level: f.suggestion.measurement, categories: null, settings: f.suggestion.settings }
          : { ...common, overlapping: false, several: f.several || f.code ? { separator: '', code: f.code } : null, leaveOut: [], shape: 'matrix', roles: [], missing: '', level: f.measurement, categories: f.categories, settings: { ...DEFAULTS, ...f.settings } },
      );
    } catch (e) {
      setError(String(e));
    }
  }, []);

  const choose = useCallback(async () => {
    const path = await chooseFile({ title: 'Open coded data', multiple: false, filters: [{ name: 'Coded data', extensions: ['csv', 'tsv', 'txt', 'xlsx', 'xlsm', 'json'] }] });
    if (path) settle(() => void load(path));
  }, [load, settle]);

  useEffect(() => {
    const w = getCurrentWindow();
    const stop = w.onCloseRequested((e) => {
      if (!dirty.current) return;
      e.preventDefault();
      setLeaving(() => () => void w.destroy());
    });
    return () => void stop.then((f) => f());
  }, []);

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
      const options = leading(result.report.measurement, result.report.coders.length, result.report.several);
      setChoices((c) => c && { ...c, lead: options.includes(c.lead) ? c.lead : options[0] });
      requestAnimationFrame(() => heading.current?.focus());
    } catch (e) {
      // Earlier results stay, marked as out of date, so agreed codes entered beside them can still be saved.
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const unitKey = (i: number) => `${outcome!.result.report.disagreements[i].unit} ${outcome!.result.units[i].id}`;
  const resolutions = outcome?.result.units.map((u, i) => decided[unitKey(i)] ?? u.resolution) ?? [];

  const saveResolved = async (): Promise<boolean> => {
    if (!outcome || !file) return false;
    const path = await chooseWhere({ title: 'Save agreed codes', defaultPath: `${file.name.replace(/\.[^.]*$/, '').replace(/ agreed$/, '')} agreed.csv`, filters: [{ name: 'CSV file', extensions: ['csv'] }] });
    if (!path) return false;
    setError(null);
    try {
      const entries = outcome.result.report.disagreements.flatMap((d, i) => (decided[unitKey(i)] ? [[d.unit, decided[unitKey(i)]] as const] : []));
      await invoke('save_resolved', { path, ask: { mapping: JSON.parse(outcome.from) }, decided: Object.fromEntries(entries) });
      setUnsaved(false);
      setSaved(`Saved to ${path.split(/[\\/]/).at(-1)}. Open that file to carry on later.`);
      return true;
    } catch (e) {
      setLeaving(null);
      setError(String(e));
      return false;
    }
  };

  // The coders, and the categories to put in order for an ordinal scale, add unused ones to or pick one from. Asked for
  // again when a choice that can change them does.
  const scaleKey =
    mapping && typeof mapping !== 'string'
      ? JSON.stringify([mapping.layout, mapping.unit, mapping.missing, mapping.leave_out, mapping.several?.separator, choices?.level === 'ordinal' || choices?.level === 'nominal'])
      : null;
  useEffect(() => {
    if (!scaleKey || !mapping || typeof mapping === 'string') return;
    let current = true;
    const categorical = mapping.measurement === 'nominal' || mapping.measurement === 'ordinal';
    invoke<Found>('found', { ask: { mapping } })
      .then(({ categories: result, coders }) => {
        if (!current) return;
        setChoices((c) => c && { ...c, coders });
        if (!categorical) return;
        setError('Err' in result ? result.Err : null);
        if ('Err' in result) return;
        const found = result.Ok;
        // An order already set is kept, with new categories at the end. One that was in the data and no longer is goes,
        // such as a code now marked as missing; one the user added stays.
        setChoices((c) => {
          if (!c?.categories) return c && { ...c, found, categories: found };
          const kept = c.categories.filter((x) => found.includes(x) || !c.found?.includes(x));
          return { ...c, found, categories: [...kept, ...found.filter((f) => !kept.includes(f))] };
        });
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
        <nav aria-label="Views">
          {(['agreement', 'plan'] as const).map((v) => (
            <button key={v} type="button" aria-current={view === v ? 'page' : undefined} onClick={() => setView(v)}>
              {v === 'agreement' ? 'Agreement' : 'Plan a check'}
            </button>
          ))}
        </nav>
        <button type="button" className="btn light" onClick={choose} aria-keyshortcuts="Control+O">
          Open data…
        </button>
      </header>
      {error && (
        <div className="error" role="alert">
          {error}
        </div>
      )}
      <div className="view" hidden={view !== 'plan'}>
        <Plan found={outcome && sharesIn(outcome.result.report)} />
      </div>
      {!file || !choices ? (
        <main className="welcome" hidden={view !== 'agreement'}>
          <h2>Measure agreement between raters</h2>
          <p>Open a CSV or Excel file of ratings to see how well your coders agree and where they differ.</p>
          <button type="button" className="btn primary" onClick={choose}>
            Open data…
          </button>
          <p className="hint">Two layouts work: one row per unit with a column for each coder, or one row for each unit and coder. Your data stays on this computer.</p>
        </main>
      ) : (
        <div className="work" hidden={view !== 'agreement'}>
          <Setup
            file={file}
            choices={choices}
            problem={typeof mapping === 'string' ? mapping : null}
            busy={busy}
            onChange={(change) => setChoices((c) => c && { ...c, ...change })}
            onSheet={(s) => file.kind === 'table' && settle(() => void load(file.path, s))}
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
                resolutions={resolutions}
                unsaved={unsaved}
                saved={saved}
                onSave={saveResolved}
                onResolve={(i, r) => {
                  setDecided((d) => ({ ...d, [unitKey(i)]: r }));
                  setUnsaved(true);
                  setSaved('');
                }}
                onChange={(change) => setChoices((c) => c && { ...c, ...change })}
              />
            ) : (
              <p className="empty">{busy ? 'Calculating…' : 'Check the setup, then choose Calculate agreement.'}</p>
            )}
          </main>
        </div>
      )}
      {leaving && (
        <Unsaved
          onSave={async () => {
            if (await saveResolved()) {
              setLeaving(null);
              leaving();
            }
          }}
          onDiscard={() => {
            setUnsaved(false);
            setLeaving(null);
            leaving();
          }}
          onStay={() => setLeaving(null)}
        />
      )}
    </div>
  );
}

function Unsaved({ onSave, onDiscard, onStay }: { onSave: () => void; onDiscard: () => void; onStay: () => void }) {
  const box = useRef<HTMLDialogElement>(null);
  useEffect(() => box.current?.showModal(), []);
  return (
    <dialog ref={box} aria-labelledby="unsaved" onCancel={onStay}>
      <h2 id="unsaved">Save the agreed codes first?</h2>
      <p>You have entered agreed codes or reasons that are not saved yet.</p>
      <div className="choices">
        <button type="button" className="btn primary" onClick={onSave}>
          Save agreed codes…
        </button>
        <button type="button" className="btn" onClick={onDiscard}>
          Discard them
        </button>
        <button type="button" className="btn" onClick={onStay}>
          Go back
        </button>
      </div>
    </dialog>
  );
}

