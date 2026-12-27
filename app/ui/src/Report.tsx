// The report builder: which rounds, which parts, a look at the result, and the file to save.

import { invoke } from '@tauri-apps/api/core';
import { save as chooseWhere } from '@tauri-apps/plugin-dialog';
import { useEffect, useId, useState } from 'react';
import type { Coefficient, Keep, KeepPassages, ProjectView } from './types';
import { today } from './words';

const PARTS = [
  { key: 'log', name: 'Reliability log over the rounds', hint: 'A table and chart of each round, and each code from round to round.' },
  { key: 'write_up', name: 'Write-up', hint: 'The APA-style paragraph and its reference.' },
  { key: 'coefficients', name: 'Every coefficient', hint: '' },
  { key: 'categories', name: 'Reliability of each category', hint: '' },
  { key: 'pairs', name: 'Each pair of coders', hint: 'For rounds with three or more coders.' },
  { key: 'confusion', name: 'Confusion matrix', hint: '' },
  { key: 'drift', name: 'Coder drift', hint: 'For units listed in the order they were coded.' },
  { key: 'disagreements', name: 'Units and passages where coders differed', hint: "Includes your participants' words. Check that you may share them." },
] as const;

const FORMATS = [
  { format: 'docx', name: 'Word (.docx)' },
  { format: 'pdf', name: 'PDF, tagged for screen readers' },
  { format: 'html', name: 'Web page (.html)' },
  { format: 'csv', name: 'Numbers as CSV' },
  { format: 'json', name: 'Results as JSON' },
] as const;

interface Props {
  project: ProjectView;
  /** The open results, when they are not a round of the project. */
  open: Keep | null;
  /** The open check of passages, when the project does not hold it. */
  openPassages: KeepPassages | null;
  follow: Coefficient | null;
  /** Counts the changes to the project, so the preview follows them. */
  changes: number;
}

export function Report({ project, open, openPassages, follow, changes }: Props) {
  const id = useId();
  const [title, setTitle] = useState('Reliability report');
  const [opening, setOpening] = useState('');
  const [left, setLeft] = useState<number[]>([]);
  const [withOpen, setWithOpen] = useState<boolean | null>(null);
  const [leftPassages, setLeftPassages] = useState<number[]>([]);
  const [withPassages, setWithPassages] = useState<boolean | null>(null);
  const [parts, setParts] = useState<Record<(typeof PARTS)[number]['key'], boolean>>({ log: true, write_up: true, coefficients: true, categories: true, pairs: false, confusion: false, drift: false, disagreements: false });
  const [size, setSize] = useState('30');
  const [format, setFormat] = useState<(typeof FORMATS)[number]['format']>('docx');
  const [page, setPage] = useState<{ html: string } | string | null>(null);
  const [said, setSaid] = useState<{ text: string; bad: boolean } | null>(null);

  const rounds = project.rounds.map((_, i) => i).filter((i) => !left.includes(i));
  // Open results go in by themselves only when there are no rounds to report on.
  const empty = project.rounds.length + project.passages.length === 0;
  const include = open !== null && (withOpen ?? empty);
  const passages = project.passages.map((_, i) => i).filter((i) => !leftPassages.includes(i));
  const includePassages = openPassages !== null && (withPassages ?? empty);
  const wanted = { plan: { title, opening, date: today(), parts, window: Number(size) || 0, follow }, rounds, open: include ? open : null, passages, open_passages: includePassages ? openPassages : null };
  const key = JSON.stringify([wanted, changes]);
  const nothing = rounds.length + passages.length === 0 && !include && !includePassages;

  useEffect(() => {
    if (nothing) return setPage(null);
    let current = true;
    const wait = setTimeout(() => {
      invoke<string>('preview_report', { wanted }).then(
        (html) => current && setPage({ html }),
        (e) => current && setPage(String(e)),
      );
    }, 350);
    return () => {
      current = false;
      clearTimeout(wait);
    };
    // The key holds everything the preview is made from.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key, nothing]);

  if (empty && !open && !openPassages)
    return (
      <main className="rounds">
        <h2>Report</h2>
        <p>Calculate agreement for a file, or open a project, and then build a report on it here.</p>
      </main>
    );

  const save = async () => {
    const name = FORMATS.find((f) => f.format === format)!.name;
    const path = await chooseWhere({ title: 'Save the report', defaultPath: `${title.replace(/[\\/:*?"<>|]/g, ' ').trim() || 'Reliability report'}.${format}`, filters: [{ name, extensions: [format] }] });
    if (!path) return;
    setSaid({ text: 'Saving…', bad: false });
    try {
      await invoke('save_report', { path, wanted, format });
      setSaid({ text: `Saved to ${path.split(/[\\/]/).at(-1)}.`, bad: false });
    } catch (e) {
      setSaid({ text: String(e), bad: true });
    }
  };
  const data = format === 'csv' || format === 'json';

  return (
    <div className="work">
      <form
        className="setup"
        aria-label="Report"
        onSubmit={(e) => {
          e.preventDefault();
          if (!nothing) void save();
        }}
      >
        <div className="scroll">
          <h2>Report</h2>
          <label className="field">
            Title
            <input value={title} onChange={(e) => setTitle(e.target.value)} />
          </label>
          <label className="field">
            Your own opening
            <textarea rows={3} value={opening} onChange={(e) => setOpening(e.target.value)} />
          </label>
          <fieldset>
            <legend>Report on</legend>
            {project.rounds.map((r, i) => (
              <label className="check" key={i}>
                <input type="checkbox" checked={!left.includes(i)} onChange={(e) => setLeft(e.target.checked ? left.filter((x) => x !== i) : [...left, i])} />
                {r.name}
              </label>
            ))}
            {open && (
              <label className="check">
                <input type="checkbox" checked={include} onChange={(e) => setWithOpen(e.target.checked)} />
                {open.details.name} (open now, not kept as a round)
              </label>
            )}
            {project.passages.map((c, i) => (
              <label className="check" key={`p${i}`}>
                <input type="checkbox" checked={!leftPassages.includes(i)} onChange={(e) => setLeftPassages(e.target.checked ? leftPassages.filter((x) => x !== i) : [...leftPassages, i])} />
                {c.name} (passages)
              </label>
            ))}
            {openPassages && (
              <label className="check">
                <input type="checkbox" checked={includePassages} onChange={(e) => setWithPassages(e.target.checked)} />
                {openPassages.details.name} (open now, not kept)
              </label>
            )}
          </fieldset>
          <fieldset>
            <legend>What to include</legend>
            {PARTS.map((p) => (
              <label className="check" key={p.key}>
                <input type="checkbox" checked={parts[p.key]} onChange={(e) => setParts({ ...parts, [p.key]: e.target.checked })} />
                <span>
                  {p.name}
                  {p.hint && <span className="hint block">{p.hint}</span>}
                </span>
              </label>
            ))}
          </fieldset>
          {parts.drift && (
            <label className="field">
              Units in each window for drift
              <input value={size} inputMode="numeric" onChange={(e) => setSize(e.target.value)} />
            </label>
          )}
        </div>
        <div className="go">
          <label className="field">
            Save as
            <select value={format} aria-describedby={`${id}d`} onChange={(e) => setFormat(e.target.value as typeof format)}>
              {FORMATS.map((f) => (
                <option key={f.format} value={f.format}>
                  {f.name}
                </option>
              ))}
            </select>
          </label>
          <p className="hint" id={`${id}d`} hidden={!data}>
            This holds every number of the chosen rounds, whatever parts are ticked, and none of your participants' words.
          </p>
          <button type="submit" className="btn primary" aria-disabled={nothing}>
            Save report…
          </button>
          <p role="status" className={said?.bad ? 'problem' : undefined}>
            {nothing ? 'Choose at least one round.' : said?.text}
          </p>
        </div>
      </form>
      <main className="preview">{typeof page === 'string' ? <p className="callout warn">{page}</p> : page ? <iframe title="Preview of the report" sandbox="" srcDoc={page.html} /> : <p className="empty">{nothing ? 'Choose what to report on.' : 'Preparing the preview…'}</p>}</main>
    </div>
  );
}
