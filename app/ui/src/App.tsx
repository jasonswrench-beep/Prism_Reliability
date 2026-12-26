import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { open as chooseFile, save as chooseWhere } from '@tauri-apps/plugin-dialog';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import logo from './assets/Prism-Reliability.svg';
import { Plan } from './Plan';
import { Report } from './Report';
import { Results } from './Results';
import { columnsFrom, rolesOf } from './roles';
import { Ask, RoundDetails, Rounds } from './Rounds';
import { Setup, type Choices } from './Setup';
import type { Coefficient, Details, Found, Keep, Mapping, Opened, OpenedRound, Outcome, ProjectView, Resolution } from './types';
import { leading, sharesIn, today } from './words';

const DEFAULTS = { confidence: 0.95, replications: 10000, seed: 20261226, high_agreement: 0.8, low_coefficient: 0.6 };

/** The choices as the program needs them, or what is still to be chosen. */
function mappingFrom(c: Choices, file: Opened): Mapping | string {
  const columns = file.kind === 'table' ? columnsFrom(c.roles, c.shape, c.overlapping) : { layout: { kind: 'matrix' as const, coders: [] }, unit: null, text: null, agreed: null, reason: null };
  if (typeof columns === 'string') return columns;
  if (Number.isNaN(c.settings.minimum)) return 'Type a minimum above 0 and below 1, or leave it empty.';
  const missing = c.missing.split(',').map((m) => m.trim()).filter(Boolean);
  const several = c.level === 'nominal' ? c.several : null;
  return { ...columns, several, leave_out: c.leaveOut, missing, measurement: c.level, categories: !several && (c.level === 'ordinal' || c.level === 'nominal') ? c.categories : null, settings: c.settings };
}

/** The setup's choices for a file read this way. */
function choicesFrom(f: Opened, m: Mapping, lead: Coefficient, described: boolean): Choices {
  return {
    lead,
    described,
    coders: [],
    overlapping: m.layout.kind === 'prism_qda' && m.layout.overlapping,
    several: m.several,
    leaveOut: m.leave_out,
    shape: m.layout.kind,
    roles: f.kind === 'table' ? rolesOf(m, f.columns.length) : [],
    missing: m.missing.join(', '),
    level: m.measurement,
    categories: m.categories,
    settings: m.settings,
  };
}

/** How a finished request from another program is read. */
function asSent(f: Opened & { kind: 'request' }): Mapping {
  const several = f.several || f.code ? { separator: '', code: f.code } : null;
  return { layout: { kind: 'matrix', coders: [] }, unit: null, text: null, agreed: null, reason: null, several, leave_out: [], missing: [], measurement: f.measurement, categories: f.categories, settings: { ...DEFAULTS, ...f.settings } };
}

const PROJECT = 'prismrel';
const isProject = (path: string) => path.toLowerCase().endsWith(`.${PROJECT}`);
const fileName = (path: string) => path.split(/[\\/]/).at(-1)!;
const VIEWS = { agreement: 'Agreement', rounds: 'Rounds', report: 'Report', plan: 'Plan a check' };

export function App() {
  const [file, setFile] = useState<Opened | null>(null);
  const [choices, setChoices] = useState<Choices | null>(null);
  const [outcome, setOutcome] = useState<{ result: Outcome; from: string } | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const heading = useRef<HTMLHeadingElement>(null);
  const [view, setView] = useState<keyof typeof VIEWS>('agreement');
  // Agreed codes entered since the file was opened, by the unit's place and name, so they outlast a new calculation.
  const [decided, setDecided] = useState<Record<string, Resolution>>({});
  const [unsaved, setUnsaved] = useState(false);
  const [saved, setSaved] = useState('');
  /** What waits while the user settles unsaved codes or an unsaved project. */
  const [leaving, setLeaving] = useState<{ what: 'codes' | 'project'; then: () => void } | null>(null);
  const dirty = useRef({ codes: false, project: false });

  const [project, setProject] = useState<ProjectView>({ threshold: null, rounds: [], log: null });
  const [projectPath, setProjectPath] = useState<string | null>(null);
  const [projectUnsaved, setProjectUnsaved] = useState(false);
  const [projectSaid, setProjectSaid] = useState('');
  const [follow, setFollow] = useState<Coefficient | null>(null);
  /** Counts changes to the project. */
  const [changes, setChanges] = useState(0);
  /** The round the open data came from or was last kept as. */
  const [round, setRound] = useState<number | null>(null);
  const [keeping, setKeeping] = useState(false);
  dirty.current = { codes: unsaved, project: projectUnsaved };
  const settle = useCallback((what: 'codes' | 'project', then: () => void) => (dirty.current[what] ? setLeaving({ what, then }) : then()), []);

  useEffect(() => {
    let current = true;
    invoke<ProjectView>('project', { coefficient: follow }).then((p) => current && setProject(p));
    return () => {
      current = false;
    };
  }, [follow, changes]);

  const show = useCallback((f: Opened) => {
    setFile(f);
    setOutcome(null);
    setDecided({});
    setUnsaved(false);
    setSaved('');
    setRound(null);
    setView('agreement');
    setChoices(choicesFrom(f, f.kind === 'table' ? f.suggestion : asSent(f), 'krippendorff_alpha', true));
  }, []);

  const load = useCallback(
    async (path: string, sheet: string | null = null) => {
      setError(null);
      try {
        show(await invoke<Opened>('open_file', { path, sheet }));
      } catch (e) {
        setError(String(e));
      }
    },
    [show],
  );

  const loadProject = useCallback(async (path: string) => {
    setError(null);
    try {
      await invoke('open_project', { path });
      setProjectPath(path);
      setProjectUnsaved(false);
      setProjectSaid('');
      setRound(null);
      setFollow(null);
      setChanges((n) => n + 1);
      setView('rounds');
    } catch (e) {
      setError(String(e));
    }
  }, []);

  const openPath = useCallback((path: string) => (isProject(path) ? settle('project', () => void loadProject(path)) : settle('codes', () => void load(path))), [load, loadProject, settle]);

  const choose = useCallback(async () => {
    const path = await chooseFile({ title: 'Open coded data or a project', multiple: false, filters: [{ name: 'Coded data and projects', extensions: ['csv', 'tsv', 'txt', 'xlsx', 'xlsm', 'json', PROJECT] }] });
    if (path) openPath(path);
  }, [openPath]);

  useEffect(() => {
    const w = getCurrentWindow();
    const stop = w.onCloseRequested((e) => {
      if (!dirty.current.codes && !dirty.current.project) return;
      e.preventDefault();
      settle('codes', () => settle('project', () => void w.destroy()));
    });
    return () => void stop.then((f) => f());
  }, [settle]);

  useEffect(() => {
    invoke<string | null>('started_with').then((p) => {
      if (p) openPath(p);
    });
    invoke<Opened | null>('received')
      .then((f) => f && show(f))
      .catch((e) => setError(String(e)));
  }, [openPath, show]);

  const saveProject = useCallback(
    async (elsewhere = false): Promise<boolean> => {
      const path = (!elsewhere && projectPath) || (await chooseWhere({ title: 'Save the project', defaultPath: projectPath ?? `Reliability project.${PROJECT}`, filters: [{ name: 'Prism Reliability project', extensions: [PROJECT] }] }));
      if (!path) return false;
      setError(null);
      try {
        await invoke('save_project', { path });
        setProjectPath(path);
        setProjectUnsaved(false);
        setProjectSaid(`Saved to ${fileName(path)}.`);
        return true;
      } catch (e) {
        setLeaving(null);
        setError(String(e));
        return false;
      }
    },
    [projectPath],
  );

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (!(e.ctrlKey || e.metaKey) || e.altKey || document.querySelector('dialog[open]')) return;
      const key = e.key.toLowerCase();
      if (key === 'o') {
        e.preventDefault();
        void choose();
      } else if (key === 's') {
        e.preventDefault();
        if (project.rounds.length > 0) void saveProject();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [choose, saveProject, project.rounds.length]);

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

  /** The agreed codes entered here, by the unit's place. */
  const byPlace = (): Record<number, Resolution> => Object.fromEntries(outcome!.result.report.disagreements.flatMap((d, i) => (decided[unitKey(i)] ? [[d.unit, decided[unitKey(i)]] as const] : [])));

  const asRound = (details: Details): Keep => ({ details, mapping: JSON.parse(outcome!.from), decided: byPlace(), lead: choices!.lead, described: choices!.described });
  const changed = () => {
    setProjectUnsaved(true);
    setProjectSaid('');
    setChanges((n) => n + 1);
  };
  const keepRound = async (details: Details, replace: number | null) => {
    setError(null);
    try {
      setRound(await invoke<number>('keep_round', { keep: asRound(details), replace }));
      // The project now holds the agreed codes, and is itself unsaved.
      setUnsaved(false);
      setSaved(`Kept in ${details.name}.`);
      changed();
      return true;
    } catch (e) {
      setError(String(e));
      return false;
    }
  };
  const changeProject = async (change: object, then?: () => void) => {
    setError(null);
    try {
      await invoke('change_project', { change });
      then?.();
      changed();
    } catch (e) {
      setError(String(e));
    }
  };
  const setThreshold = async (value: number | null) => {
    if (value === project.threshold) return;
    await changeProject({ kind: 'threshold', value });
    if (project.rounds.length === 0) setProjectUnsaved(false);
  };
  const openRound = async (i: number) => {
    setError(null);
    try {
      const o = await invoke<OpenedRound>('open_round', { round: i });
      const c = choicesFrom(o.file, o.mapping, o.lead, o.described);
      const names = o.outcome.report.disagreements.map((d, k) => [d.unit, o.outcome.units[k].id] as const);
      setFile(o.file);
      setChoices(c);
      setOutcome({ result: o.outcome, from: JSON.stringify(mappingFrom(c, o.file)) });
      setDecided(Object.fromEntries(names.flatMap(([unit, id]) => (o.decided[unit] ? [[`${unit} ${id}`, o.decided[unit]]] : []))));
      setUnsaved(false);
      setSaved('');
      setRound(i);
      setView('agreement');
      requestAnimationFrame(() => heading.current?.focus());
    } catch (e) {
      setError(String(e));
    }
  };

  const saveResolved = async (): Promise<boolean> => {
    if (!outcome || !file) return false;
    const path = await chooseWhere({ title: 'Save agreed codes', defaultPath: `${file.name.replace(/\.[^.]*$/, '').replace(/ agreed$/, '')} agreed.csv`, filters: [{ name: 'CSV file', extensions: ['csv'] }] });
    if (!path) return false;
    setError(null);
    try {
      await invoke('save_resolved', { path, ask: { mapping: JSON.parse(outcome.from) }, decided: byPlace() });
      setUnsaved(false);
      setSaved(`Saved to ${fileName(path)}. Open that file to carry on later.`);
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

  // The same object while the results are the same, so views that compute from it do not start over.
  const from = outcome?.from;
  const shown = useMemo(() => (from ? (JSON.parse(from) as Mapping) : null), [from]);
  const openKeep = outcome && file && round === null ? asRound({ name: file.name.replace(/\.[^.]*$/, ''), date: '', codebook: '', note: '' }) : null;
  /** Goes on with what waited, which may itself have something to settle. */
  const go = () => {
    dirty.current[leaving!.what] = false;
    setLeaving(null);
    leaving!.then();
  };

  return (
    <div className="app">
      <header className="top">
        <img src={logo} alt="" />
        <h1>Prism Reliability</h1>
        {file && <span className="file">{file.name}</span>}
        <nav aria-label="Views">
          {(Object.keys(VIEWS) as (keyof typeof VIEWS)[]).map((v) => (
            <button key={v} type="button" aria-current={view === v ? 'page' : undefined} onClick={() => setView(v)}>
              {VIEWS[v]}
              {v === 'rounds' && project.rounds.length > 0 && ` (${project.rounds.length})`}
            </button>
          ))}
        </nav>
        <button type="button" className="btn light" onClick={choose} aria-keyshortcuts="Control+O">
          Open…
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
      <div className="view" hidden={view !== 'rounds'}>
        <Rounds
          project={project}
          name={projectPath && fileName(projectPath)}
          unsaved={projectUnsaved}
          said={projectSaid}
          onFollow={setFollow}
          onThreshold={setThreshold}
          onOpen={(i) => settle('codes', () => void openRound(i))}
          onDetails={(i, details) => changeProject({ kind: 'details', round: i, details })}
          onRemove={(i) => changeProject({ kind: 'remove', round: i }, () => setRound((r) => (r === null || r === i ? null : r > i ? r - 1 : r)))}
          onEarlier={(i) => changeProject({ kind: 'earlier', round: i }, () => setRound((r) => (r === i ? i - 1 : r === i - 1 ? i : r)))}
          onSave={saveProject}
        />
      </div>
      {view === 'report' && <Report project={project} open={openKeep} follow={follow} changes={changes} />}
      {!file || !choices ? (
        <main className="welcome" hidden={view !== 'agreement'}>
          <h2>Measure agreement between raters</h2>
          <p>Open a CSV or Excel file of ratings to see how well your coders agree and where they differ.</p>
          <button type="button" className="btn primary" onClick={choose}>
            Open data…
          </button>
          <p className="hint">You can also open a project you saved. Two layouts work for data: one row per unit with a column for each coder, or one row for each unit and coder. Your data stays on this computer.</p>
        </main>
      ) : (
        <div className="work" hidden={view !== 'agreement'}>
          <Setup
            file={file}
            choices={choices}
            problem={typeof mapping === 'string' ? mapping : null}
            busy={busy}
            onChange={(change) => setChoices((c) => c && { ...c, ...change })}
            onSheet={(s) => file.kind === 'table' && settle('codes', () => void load(file.path, s))}
            onCalculate={calculate}
          />
          <main className="results" aria-busy={busy}>
            {outcome ? (
              <Results
                key={outcome.from}
                outcome={outcome.result}
                mapping={shown!}
                threshold={project.threshold}
                onThreshold={setThreshold}
                actions={
                  <div className="choices">
                    {round !== null && project.rounds[round] && (
                      <button type="button" className="btn" onClick={() => void keepRound(detailsOf(project.rounds[round]), round)}>
                        Update {project.rounds[round].name}
                      </button>
                    )}
                    <button type="button" className="btn" onClick={() => setKeeping(true)}>
                      {round === null ? 'Keep as a round…' : 'Keep as a new round…'}
                    </button>
                  </div>
                }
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
      {keeping && outcome && (
        <RoundDetails
          title="Keep these results as a round"
          start={{ name: `Round ${project.rounds.length + 1}`, date: today(), codebook: project.rounds.at(-1)?.codebook ?? '', note: '' }}
          button="Keep the round"
          onClose={() => setKeeping(false)}
          onSave={async (d) => {
            const kept = await keepRound(d, null);
            setKeeping(false);
            if (kept) setView('rounds');
          }}
        />
      )}
      {leaving && (
        <Unsaved
          key={leaving.what}
          what={leaving.what}
          onSave={async () => {
            if (await (leaving.what === 'codes' ? saveResolved() : saveProject())) go();
          }}
          onDiscard={() => {
            if (leaving.what === 'codes') setUnsaved(false);
            else setProjectUnsaved(false);
            go();
          }}
          onStay={() => setLeaving(null)}
        />
      )}
    </div>
  );
}

const detailsOf = ({ name, date, codebook, note }: Details): Details => ({ name, date, codebook, note });

const UNSAVED = {
  codes: { title: 'Save the agreed codes first?', text: 'You have entered agreed codes or reasons that are not saved yet.', save: 'Save agreed codes…', discard: 'Discard them' },
  project: { title: 'Save the project first?', text: 'Your rounds have changes that are not saved in a project file yet.', save: 'Save project', discard: 'Discard the changes' },
};

function Unsaved({ what, onSave, onDiscard, onStay }: { what: keyof typeof UNSAVED; onSave: () => void; onDiscard: () => void; onStay: () => void }) {
  const words = UNSAVED[what];
  return (
    <Ask title={words.title} onClose={onStay}>
      <p>{words.text}</p>
      <div className="choices">
        <button type="button" className="btn primary" onClick={onSave}>
          {words.save}
        </button>
        <button type="button" className="btn" onClick={onDiscard}>
          {words.discard}
        </button>
        <button type="button" className="btn" onClick={onStay}>
          Go back
        </button>
      </div>
    </Ask>
  );
}
