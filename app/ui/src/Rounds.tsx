// The rounds of a project side by side, and the threshold below which a value is flagged.

import { useEffect, useId, useRef, useState, type ReactNode } from 'react';
import type { Coefficient, Details, ProjectView } from './types';
import { COEFFICIENTS, MEASURES, num, percent, plural, signed } from './words';

/** A question that waits for an answer. Escape takes the last button's way out. */
export function Ask({ title, children, onClose }: { title: string; children: ReactNode; onClose: () => void }) {
  const box = useRef<HTMLDialogElement>(null);
  const id = useId();
  useEffect(() => box.current?.showModal(), []);
  return (
    <dialog
      ref={box}
      aria-labelledby={id}
      onCancel={(e) => {
        e.preventDefault();
        onClose();
      }}
    >
      <h2 id={id}>{title}</h2>
      {children}
    </dialog>
  );
}

/** What the team says about a round, to fill in when it is kept or later. */
export function RoundDetails({ title, start, button, onSave, onClose }: { title: string; start: Details; button: string; onSave: (d: Details) => void; onClose: () => void }) {
  const [d, setD] = useState(start);
  const field = (k: keyof Details) => ({ value: d[k], onChange: (e: { target: { value: string } }) => setD({ ...d, [k]: e.target.value }) });
  return (
    <Ask title={title} onClose={onClose}>
      <form
        className="details"
        onSubmit={(e) => {
          e.preventDefault();
          if (d.name.trim()) onSave({ ...d, name: d.name.trim(), codebook: d.codebook.trim() });
        }}
      >
        <label className="field">
          Name
          <input required {...field('name')} />
        </label>
        <label className="field">
          Date coded
          <input type="date" {...field('date')} />
        </label>
        <label className="field">
          Codebook version
          <input placeholder="Such as v2" {...field('codebook')} />
        </label>
        <label className="field">
          Notes
          <textarea rows={3} {...field('note')} />
        </label>
        <div className="choices">
          <button type="submit" className="btn primary">
            {button}
          </button>
          <button type="button" className="btn" onClick={onClose}>
            Cancel
          </button>
        </div>
      </form>
    </Ask>
  );
}

interface NumberBox {
  label: string;
  placeholder: string;
  hint: string;
  /** What to type, said when the number cannot be used. */
  wrong: string;
  value: number | null;
  valid: (v: number) => boolean;
  /** Given what was typed, which is not a number when it cannot be read or is out of range. */
  onChange: (v: number | null) => void;
}

/** A number that may be left empty. */
export function NumberBox({ label, placeholder, hint, wrong, value, valid, onChange }: NumberBox) {
  const id = useId();
  const read = (t: string) => (t.trim() ? (valid(Number(t)) ? Number(t) : NaN) : null);
  const [typed, setTyped] = useState(value === null ? '' : String(value));
  useEffect(() => setTyped((t) => (Number.isNaN(value) || read(t) === value ? t : value === null ? '' : String(value))), [value]);
  const usable = !Number.isNaN(read(typed));
  return (
    <div className="field">
      <label htmlFor={id}>{label}</label>
      <input
        id={id}
        value={typed}
        inputMode="decimal"
        placeholder={placeholder}
        aria-invalid={!usable}
        aria-describedby={`${id}h`}
        onChange={(e) => {
          setTyped(e.target.value);
          onChange(read(e.target.value));
        }}
      />
      <span className={usable ? 'hint' : 'problem'} id={`${id}h`} role="status">
        {usable ? hint : wrong}
      </span>
    </div>
  );
}

export const Threshold = ({ value, onChange }: { value: number | null; onChange: (v: number | null) => void }) => (
  <NumberBox
    label="Flag values below"
    placeholder="No threshold"
    hint="Your team sets this. Krippendorff (2004) suggests 0.800, or 0.667 for tentative conclusions."
    wrong="Type a number from -1 to 1, such as 0.8."
    value={value}
    valid={(v) => Math.abs(v) <= 1}
    onChange={(v) => !Number.isNaN(v) && onChange(v)}
  />
);

export const Chart = ({ svg }: { svg: string }) => <div className="chart" dangerouslySetInnerHTML={{ __html: svg }} />;

const level = (c: number) => `${Math.round(c * 1000) / 10}%`;

interface Props {
  project: ProjectView;
  /** The project's file, its unsaved changes and where it was last saved. */
  name: string | null;
  unsaved: boolean;
  said: string;
  onFollow: (c: Coefficient) => void;
  onThreshold: (v: number | null) => void;
  onOpen: (round: number) => void;
  onDetails: (round: number, d: Details) => void;
  onRemove: (round: number) => void;
  onEarlier: (round: number) => void;
  onSave: (elsewhere: boolean) => void;
  onOpenPassages: (check: number) => void;
  onPassageDetails: (check: number, d: Details) => void;
  onRemovePassages: (check: number) => void;
}

export function Rounds({ onOpen, onDetails, onRemove, onEarlier, onFollow, ...rest }: Props) {
  const { project: p, name, unsaved, said, onThreshold, onSave } = rest;
  const [editing, setEditing] = useState<number | null>(null);
  const [removing, setRemoving] = useState<number | null>(null);
  const log = p.log;
  if (!log && p.passages.length === 0)
    return (
      <main className="rounds">
        <h2>Rounds of coding</h2>
        <p>Follow reliability from one round of coding to the next, such as before and after you revise the codebook.</p>
        <p>Open a round's data and calculate agreement, then choose Keep as a round. To go on with a project you saved, open its file.</p>
      </main>
    );
  return (
    <main className="rounds">
      <h2>Rounds of coding</h2>
      <div className="saving">
        <button type="button" className="btn primary" onClick={() => onSave(false)} aria-keyshortcuts="Control+S">
          {name ? 'Save project' : 'Save project…'}
        </button>
        {name && (
          <button type="button" className="btn" onClick={() => onSave(true)}>
            Save a copy…
          </button>
        )}
        <span role="status">
          {said || name} {unsaved && 'Not saved yet.'}
        </span>
      </div>
      <p className="hint">The project file holds a copy of each round's data, including your participants' words. Store it as carefully as the data.</p>
      {log && <Log {...{ log, p, onFollow, onThreshold, onOpen, onEarlier, setEditing, setRemoving }} />}
      {!log && <Threshold value={p.threshold} onChange={onThreshold} />}
      {p.passages.length > 0 && <Passages {...rest} />}
      {editing !== null && (
        <RoundDetails
          title={`Details of ${p.rounds[editing].name}`}
          start={p.rounds[editing]}
          button="Save details"
          onClose={() => setEditing(null)}
          onSave={({ name, date, codebook, note }) => {
            onDetails(editing, { name, date, codebook, note });
            setEditing(null);
          }}
        />
      )}
      {removing !== null && (
        <Remove
          name={p.rounds[removing].name}
          what="round"
          onClose={() => setRemoving(null)}
          onRemove={() => {
            onRemove(removing);
            setRemoving(null);
          }}
        />
      )}
    </main>
  );
}

type LogProps = Pick<Props, 'onFollow' | 'onThreshold' | 'onOpen' | 'onEarlier'> & { log: NonNullable<ProjectView['log']>; p: ProjectView; setEditing: (i: number) => void; setRemoving: (i: number) => void };

/** The rounds of coded units, with one coefficient followed over them. */
function Log({ log, p, onFollow, onThreshold, onOpen, onEarlier, setEditing, setRemoving }: LogProps) {
  const levels = new Set(log.rows.map((r) => r.confidence));
  return (
    <>
      <div className="row">
        <label className="field">
          Coefficient to follow
          <select value={log.coefficient} onChange={(e) => onFollow(e.target.value as Coefficient)}>
            {log.options.map((c) => (
              <option key={c} value={c}>
                {COEFFICIENTS[c].name}
              </option>
            ))}
          </select>
        </label>
        <Threshold value={p.threshold} onChange={onThreshold} />
      </div>
      {log.cautions.map((c) => (
        <p className="callout warn" key={c}>
          {c}
        </p>
      ))}
      {log.rows.filter((r) => r.value !== null).length > 1 && <Chart svg={log.svg} />}
      {log.changes.map((c) => (
        <p key={c}>{c}</p>
      ))}
      <div className="wide">
        <table className="data">
          <caption>{COEFFICIENTS[log.coefficient].name} for each round</caption>
          <thead>
            <tr>
              <th scope="col">Round</th>
              <th scope="col">Codebook</th>
              <th scope="col">Units used</th>
              <th scope="col">Percent agreement</th>
              <th scope="col">Value</th>
              <th scope="col">{levels.size === 1 ? `${level(log.rows[0].confidence)} interval` : 'Interval'}</th>
              <th scope="col">Change</th>
              <th scope="col">
                <span className="sr">Actions</span>
              </th>
            </tr>
          </thead>
          <tbody>
            {p.rounds.map((r, i) => {
              const x = log.rows[i];
              return (
                <tr key={i}>
                  <th scope="row">
                    {r.name}
                    <span className="hint">
                      {[r.date, r.file, plural(r.coders.length, 'coder')].filter(Boolean).join(' · ')}
                      {r.note && <br />}
                      {r.note}
                    </span>
                  </th>
                  <td>{r.codebook || '—'}</td>
                  <td>{x.units.toLocaleString('en-US')}</td>
                  <td>{x.percent_agreement === null ? '—' : percent(x.percent_agreement)}</td>
                  <td>
                    {x.value === null ? '—' : num(x.value)}
                    {x.below && <span className="flag">Below threshold</span>}
                  </td>
                  <td>
                    {x.interval ? `${num(x.interval.low)} to ${num(x.interval.high)}` : '—'}
                    {levels.size > 1 && x.interval && ` (${level(x.confidence)})`}
                  </td>
                  <td>{x.change === null ? '—' : signed(x.change)}</td>
                  <td className="acts">
                    <button type="button" className="btn" aria-label={`Open ${r.name}`} onClick={() => onOpen(i)}>
                      Open
                    </button>
                    <button type="button" className="btn" aria-label={`Edit the details of ${r.name}`} onClick={() => setEditing(i)}>
                      Edit
                    </button>
                    {i > 0 && (
                      <button type="button" className="btn" aria-label={`Move ${r.name} one place up`} onClick={() => onEarlier(i)}>
                        Move up
                      </button>
                    )}
                    <button type="button" className="btn" aria-label={`Remove ${r.name}`} onClick={() => setRemoving(i)}>
                      Remove
                    </button>
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
      {log.codes.length > 0 && p.rounds.length > 1 && (
        <div className="wide">
          <table className="data">
            <caption>
              Krippendorff's alpha for each code in each round
              <span className="hint">Each code against all the others. It shows which definitions a new codebook made clearer.</span>
            </caption>
            <thead>
              <tr>
                <th scope="col">Code</th>
                {p.rounds.map((r, i) => (
                  <th scope="col" key={i}>
                    {r.name}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {log.codes.map((c) => (
                <tr key={c.name}>
                  <th scope="row">{c.name}</th>
                  {c.alphas.map((a, i) => (
                    <td key={i}>{a === null ? '—' : num(a)}</td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </>
  );
}

/** The checks of where passages start and stop. */
function Passages({ project: p, onOpenPassages, onPassageDetails, onRemovePassages }: Omit<Props, 'onOpen' | 'onDetails' | 'onRemove' | 'onEarlier' | 'onFollow'>) {
  const [editing, setEditing] = useState<number | null>(null);
  const [removing, setRemoving] = useState<number | null>(null);
  return (
    <>
      <div className="wide">
        <table className="data">
          <caption>Agreement on where passages start and stop</caption>
          <thead>
            <tr>
              <th scope="col">Check</th>
              <th scope="col">Codebook</th>
              <th scope="col">Documents</th>
              {p.passages[0].values.map((v) => (
                <th scope="col" key={v.measure}>
                  {MEASURES[v.measure].name}
                </th>
              ))}
              <th scope="col">
                <span className="sr">Actions</span>
              </th>
            </tr>
          </thead>
          <tbody>
            {p.passages.map((c, i) => (
              <tr key={i}>
                <th scope="row">
                  {c.name}
                  <span className="hint">
                    {[c.date, c.file, plural(c.coders.length, 'coder')].filter(Boolean).join(' · ')}
                    {c.note && <br />}
                    {c.note}
                  </span>
                </th>
                <td>{c.codebook || '—'}</td>
                <td>{c.documents.toLocaleString('en-US')}</td>
                {c.values.map((v) => (
                  <td key={v.measure}>
                    {v.value === null ? '—' : num(v.value)}
                    {v.bootstrap && (
                      <span className="hint">
                        {level(c.confidence)} interval: {num(v.bootstrap.low)} to {num(v.bootstrap.high)}
                      </span>
                    )}
                    {p.threshold !== null && v.value !== null && v.value < p.threshold && <span className="flag">Below threshold</span>}
                  </td>
                ))}
                <td className="acts">
                  <button type="button" className="btn" aria-label={`Open ${c.name}`} onClick={() => onOpenPassages(i)}>
                    Open
                  </button>
                  <button type="button" className="btn" aria-label={`Edit the details of ${c.name}`} onClick={() => setEditing(i)}>
                    Edit
                  </button>
                  <button type="button" className="btn" aria-label={`Remove ${c.name}`} onClick={() => setRemoving(i)}>
                    Remove
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {editing !== null && (
        <RoundDetails
          title={`Details of ${p.passages[editing].name}`}
          start={p.passages[editing]}
          button="Save details"
          onClose={() => setEditing(null)}
          onSave={({ name, date, codebook, note }) => {
            onPassageDetails(editing, { name, date, codebook, note });
            setEditing(null);
          }}
        />
      )}
      {removing !== null && (
        <Remove
          name={p.passages[removing].name}
          what="check"
          onClose={() => setRemoving(null)}
          onRemove={() => {
            onRemovePassages(removing);
            setRemoving(null);
          }}
        />
      )}
    </>
  );
}

function Remove({ name, what, onRemove, onClose }: { name: string; what: string; onRemove: () => void; onClose: () => void }) {
  return (
    <Ask title={`Remove ${name}?`} onClose={onClose}>
      <p>Its data, settings and results will leave this project, and this cannot be undone. The file it came from stays as it is.</p>
      <div className="choices">
        <button type="button" className="btn primary" onClick={onRemove}>
          Remove the {what}
        </button>
        <button type="button" className="btn" onClick={onClose}>
          Keep it
        </button>
      </div>
    </Ask>
  );
}
