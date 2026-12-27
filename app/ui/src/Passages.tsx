// Agreement on where coders start and stop their passages: its setup and its results.

import { invoke } from '@tauri-apps/api/core';
import { useEffect, useId, useState, type ReactNode, type RefObject } from 'react';
import { NumberBox } from './Rounds';
import { Precision, Radio, Sheets } from './Setup';
import type { ColumnUse, OpenedTable, PassageOutcome, PassagesFound, Positions } from './types';
import { MEASURES, num, percent, plural } from './words';

const COLUMNS: { use: ColumnUse; name: string }[] = [
  { use: 'coder', name: "Coder's name" },
  { use: 'code', name: 'Code' },
  { use: 'start', name: 'Where the passage starts' },
  { use: 'end', name: 'Where it ends' },
  { use: 'document', name: 'Document' },
  { use: 'text', name: 'Words of the passage' },
  { use: 'length', name: 'Length of the document' },
];
const NEEDED: ColumnUse[] = ['coder', 'code', 'start', 'end'];

/** What still has to be settled before agreement on passages can be calculated. */
export function problemWith(p: Positions): string | null {
  const c = p.columns;
  if (c.kind === 'chosen' && NEEDED.some((u) => c[u] === null)) return "Choose the columns that hold the coder's name, the code, and where each passage starts and ends.";
  const wrong = Object.keys(p.lengths).find((d) => Number.isNaN(p.lengths[d]));
  if (wrong !== undefined) return `Correct the length of ${wrong}, or leave it empty.`;
  return Number.isNaN(p.settings.minimum) ? 'Type a minimum above 0 and below 1, or leave it empty.' : null;
}

/** Whether to compare the codes of units or the places of passages. */
export function Compare({ passages, onChange }: { passages: boolean; onChange: (passages: boolean) => void }) {
  const id = useId();
  return (
    <fieldset>
      <legend>What to compare</legend>
      <Radio name={id} checked={!passages} label="The codes that units got" hint="Which code each coder gave to the same unit." onPick={() => onChange(false)} />
      <Radio name={id} checked={passages} label="Where passages start and stop" hint="For coders who marked their own passages in whole documents." onPick={() => onChange(true)} />
    </fieldset>
  );
}

interface SetupProps {
  file: OpenedTable;
  positions: Positions;
  top: ReactNode;
  busy: boolean;
  onChange: (p: Positions) => void;
  onSheet: (sheet: string) => void;
  onCalculate: () => void;
}

export function PassageSetup({ file, positions: p, top, busy, onChange, onSheet, onCalculate }: SetupProps) {
  const [found, setFound] = useState<PassagesFound | null>(null);
  const problem = problemWith(p);
  const columns = p.columns;
  // The lengths do not change which documents and coders there are.
  const key = JSON.stringify([p.columns, p.end_included, p.leave_out]);
  useEffect(() => {
    let current = true;
    invoke<PassagesFound>('passages_found', { positions: { ...p, lengths: {} } }).then(
      (f) => current && setFound(f),
      () => current && setFound(null),
    );
    return () => {
      current = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key, file]);
  const documents = found && 'Ok' in found.documents ? found.documents.Ok : [];
  const unread = !problem && found && 'Err' in found.documents ? found.documents.Err : null;
  const unknown = documents.filter((d) => d.length === null && p.lengths[d.id] === undefined).length;
  return (
    <form
      className="setup"
      aria-label="Setup"
      onSubmit={(e) => {
        e.preventDefault();
        if (!problem && !busy) onCalculate();
      }}
    >
      <div className="scroll">
        <h2>Setup</h2>
        <p className="hint">{plural(file.rows, 'row')} of data.</p>
        <Sheets file={file} onSheet={onSheet} />
        {top}
        {columns.kind === 'chosen' && (
          <>
            <fieldset>
              <legend>Which column holds what</legend>
              {COLUMNS.map(({ use, name }) => (
                <label className="field plain" key={use}>
                  {name}
                  <select value={columns[use] ?? ''} onChange={(e) => onChange({ ...p, columns: { ...columns, [use]: e.target.value === '' ? null : Number(e.target.value) } })}>
                    <option value="">{NEEDED.includes(use) ? 'Choose a column' : 'Not in the file'}</option>
                    {file.columns.map((c, j) => (
                      <option key={j} value={j}>
                        {c}
                      </option>
                    ))}
                  </select>
                </label>
              ))}
            </fieldset>
            <label className="check">
              <input type="checkbox" checked={p.end_included} onChange={(e) => onChange({ ...p, end_included: e.target.checked })} />
              <span>
                The end is part of the passage
                <span className="hint block">Tick this if a passage from 5 to 9 is five characters long, not four.</span>
              </span>
            </label>
          </>
        )}
        {found && (found.coders.length > 2 || p.leave_out.length > 0) && (
          <fieldset>
            <legend>Coders to compare</legend>
            {found.coders.map((name) => (
              <label className="check" key={name}>
                <input type="checkbox" checked={!p.leave_out.includes(name)} onChange={(e) => onChange({ ...p, leave_out: e.target.checked ? p.leave_out.filter((x) => x !== name) : [...p.leave_out, name] })} />
                <span>{name}</span>
              </label>
            ))}
          </fieldset>
        )}
        <label className="check">
          <input type="checkbox" checked={p.all_coded} onChange={(e) => onChange({ ...p, all_coded: e.target.checked })} />
          <span>
            Every coder went through every document
            <span className="hint block">Then a coder with no passages in a document counts as having marked nothing there. Otherwise that coder is left out for that document.</span>
          </span>
        </label>
        {unread && (
          <p className="note" role="status">
            {unread}
          </p>
        )}
        {documents.length > 0 && (
          <details>
            <summary>
              Document lengths ({unknown === 0 ? 'all known' : `${unknown.toLocaleString('en-US')} not known`})
            </summary>
            <p className="hint">Text that nobody marked counts as agreement, so the full length matters. Count it the way your file counts places. Without it, a document is taken to end where its last passage does.</p>
            {documents.map((d) => (
              <NumberBox
                key={d.id}
                label={d.id}
                placeholder={d.length === null ? 'Not known' : String(d.length)}
                hint={d.length === null ? `The last passage ends at ${d.end}.` : 'From the file. Type a number to change it.'}
                wrong={`Type a number of at least ${d.end}.`}
                value={p.lengths[d.id] ?? null}
                valid={(v) => v >= d.end}
                onChange={(v) => {
                  const lengths = { ...p.lengths };
                  if (v === null) delete lengths[d.id];
                  else lengths[d.id] = v;
                  onChange({ ...p, lengths });
                }}
              />
            ))}
          </details>
        )}
        <Precision settings={p.settings} of="documents" onChange={(settings) => onChange({ ...p, settings })} />
      </div>
      <div className="go">
        {problem && (
          <p className="problem" role="status">
            {problem}
          </p>
        )}
        <button type="submit" className="btn primary" aria-disabled={Boolean(problem) || busy}>
          {busy ? 'Calculating…' : 'Calculate agreement'}
        </button>
      </div>
    </form>
  );
}

interface ResultProps {
  outcome: PassageOutcome;
  positions: Positions;
  stale: boolean;
  threshold: number | null;
  heading: RefObject<HTMLHeadingElement | null>;
  actions: ReactNode;
}

const PAGE = 100;

export function PassageResults({ outcome, positions: { settings }, stale, threshold, heading, actions }: ResultProps) {
  const [shown, setShown] = useState(PAGE);
  const [said, setSaid] = useState('');
  const r = outcome.report;
  const lead = r.values.find((v) => v.value !== null);
  const level = `${Math.round(settings.confidence * 1000) / 10}%`;
  const minimum = settings.minimum ?? null;
  const range = (i: { low: number; high: number } | null) => (i ? `${num(i.low)} to ${num(i.high)}` : '—');
  const left = r.documents.length - r.compared;
  const guessed = r.documents.filter((d) => d.coders.length > 1 && !d.length_given).length;
  const below = (v: number | null) => threshold !== null && v !== null && v < threshold && <span className="flag">Below threshold</span>;
  const copy = async () => {
    if ('Err' in outcome.paragraph) return;
    try {
      await navigator.clipboard.writeText(`${outcome.paragraph.Ok}\n\n${outcome.reference}`);
      setSaid('Copied.');
    } catch {
      setSaid('It could not be copied. Select the text and press Ctrl+C.');
    }
  };
  return (
    <>
      <div className="title">
        <h2 ref={heading} tabIndex={-1}>
          Results
        </h2>
        {actions}
      </div>
      <p className="hint">
        {plural(r.passages, 'passage')} by {plural(r.coders.length, 'coder')} in {plural(r.compared, 'document')} that at least two of them coded.
        {left > 0 && ` ${plural(left, 'document was', 'documents were')} left out, with one coder only.`}
      </p>
      {stale && (
        <p className="callout warn" role="status">
          The setup has changed. These results are from before the change; calculate again to update them.
        </p>
      )}
      <section className="headline" aria-label="Main result">
        <div>
          <div className="big">{num(lead?.value ?? null)}</div>
          <div>{lead ? MEASURES[lead.measure].name : 'No overall value'}</div>
        </div>
        <div className="beside">
          {lead?.bootstrap && (
            <p>
              <b>
                {level} interval: {range(lead.bootstrap)}
              </b>
            </p>
          )}
          {lead && !lead.bootstrap && <p>There is no interval, because that takes at least 5 documents.</p>}
          <p>Any two coders did the same on {percent(r.same)} of the length, on average. That ignores chance.</p>
          {lead && <p className="hint">{MEASURES[lead.measure].about}</p>}
        </div>
      </section>
      {r.overlaps > 0 && <p className="callout warn">{r.values[0].undefined_because}</p>}
      {guessed > 0 && (
        <p className="callout warn">
          The length of {plural(guessed, 'document')} is not known, so {guessed === 1 ? 'it is' : 'each is'} taken to end where the last passage does. You can type the full length under Document lengths.
        </p>
      )}
      {r.joined > 0 && <p className="hint">{plural(r.joined, 'passage was', 'passages were')} joined to another by the same coder with the same code, because the two overlap.</p>}
      <div className="wide">
        <table className="data">
          <caption>Agreement on passages</caption>
          <thead>
            <tr>
              <th scope="col">Coefficient</th>
              <th scope="col">Value</th>
              <th scope="col">{level} bootstrap interval</th>
              {minimum !== null && <th scope="col">Above {minimum}</th>}
            </tr>
          </thead>
          <tbody>
            {r.values.map((v, i) => {
              const test = outcome.tested[i];
              return (
                <tr key={v.measure}>
                  <th scope="row">
                    {MEASURES[v.measure].name} ({MEASURES[v.measure].symbol})<span className="hint">{v.undefined_because ?? MEASURES[v.measure].about}</span>
                  </th>
                  <td>
                    {num(v.value)}
                    {below(v.value)}
                  </td>
                  <td>
                    {range(v.bootstrap)}
                    {v.undefined_resamples > 0 && <span className="hint">{plural(v.undefined_resamples, 'resample')} left out, where it was undefined.</span>}
                  </td>
                  {minimum !== null && (
                    <td>
                      {test ? (test.above ? 'Yes' : 'Not shown') : '—'}
                      {test && <span className="hint">{test.result}</span>}
                    </td>
                  )}
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
      <div className="wide">
        <table className="data">
          <caption>
            Each code by itself
            <span className="hint">Whether coders gave this code to the same stretches, whatever else they marked.</span>
          </caption>
          <thead>
            <tr>
              <th scope="col">Code</th>
              {r.coders.map((c) => (
                <th scope="col" key={c}>
                  Passages by {c}
                </th>
              ))}
              <th scope="col">Alpha</th>
              <th scope="col">{level} bootstrap interval</th>
            </tr>
          </thead>
          <tbody>
            {r.by_code.map((k) => (
              <tr key={k.code}>
                <th scope="row">{r.codes[k.code]}</th>
                {k.passages.map((n, i) => (
                  <td key={i}>{n.toLocaleString('en-US')}</td>
                ))}
                <td>
                  {num(k.value)}
                  {below(k.value)}
                </td>
                <td>{range(k.bootstrap)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {r.pairs.length > 1 && (
        <div className="wide">
          <table className="data">
            <caption>Each pair of coders</caption>
            <thead>
              <tr>
                <th scope="col">Coders</th>
                <th scope="col">Documents both coded</th>
                {r.values.map((v) => (
                  <th scope="col" key={v.measure}>
                    {MEASURES[v.measure].name}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {r.pairs.map((q) => (
                <tr key={`${q.first}-${q.second}`}>
                  <th scope="row">
                    {r.coders[q.first]} and {r.coders[q.second]}
                  </th>
                  <td>{q.documents.toLocaleString('en-US')}</td>
                  {q.values.map((v, i) => (
                    <td key={i}>{num(v)}</td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
      <h3>Where coders differ</h3>
      {r.differences.length === 0 ? (
        <p>Coders marked the same stretches and gave them the same codes.</p>
      ) : (
        <>
          <div className="wide">
            <table className="data">
              <caption>{plural(r.differences.length, 'stretch', 'stretches')} where coders differ</caption>
              <thead>
                <tr>
                  <th scope="col">Document</th>
                  <th scope="col">From</th>
                  <th scope="col">To</th>
                  <th scope="col">Text</th>
                  {r.coders.map((c) => (
                    <th scope="col" key={c}>
                      {c}
                    </th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {r.differences.slice(0, shown).map((d, i) => (
                  <tr key={i}>
                    <th scope="row">{r.documents[d.document].id}</th>
                    <td>{outcome.places[i].from}</td>
                    <td>{outcome.places[i].to}</td>
                    <td className="words">{outcome.places[i].text ?? '—'}</td>
                    {d.codes.map((c, j) => (
                      <td key={j}>{c === null ? 'Did not code it' : c.length === 0 ? 'Not marked' : c.map((k) => r.codes[k]).join('; ')}</td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          {shown < r.differences.length && (
            <button type="button" className="btn" onClick={() => setShown(shown + PAGE)}>
              Show more ({shown.toLocaleString('en-US')} of {r.differences.length.toLocaleString('en-US')} shown)
            </button>
          )}
        </>
      )}
      <h3>Write-up</h3>
      {'Err' in outcome.paragraph ? (
        <p className="callout warn">{outcome.paragraph.Err}</p>
      ) : (
        <>
          <blockquote className="paper">
            <p>{outcome.paragraph.Ok}</p>
            <h4>Reference</h4>
            <p className="hanging">{outcome.reference}</p>
          </blockquote>
          <button type="button" className="btn" onClick={copy}>
            Copy
          </button>{' '}
          <span role="status">{said}</span>
        </>
      )}
    </>
  );
}
