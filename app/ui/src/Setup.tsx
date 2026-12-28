// The setup panel: how to read the file, the level of measurement and the interval.

import { useId, useState, type ReactNode } from 'react';
import { NumberBox } from './Rounds';
import { assign, ROLES, type Role, type Shape } from './roles';
import type { Coefficient, Measurement, Opened, OpenedTable, Settings, Several } from './types';
import { LEVELS, lookAlikes, orderUnchecked, plural } from './words';

export interface Choices {
  shape: Shape;
  roles: Role[];
  /** For PrismQDA's passages: those that overlap are one unit. */
  overlapping: boolean;
  several: Several | null;
  /** The coders that rows name, and those of them not compared. */
  coders: string[];
  leaveOut: string[];
  /** Codes that differ only in capital letters or spaces are the same code. */
  anyCase: boolean;
  /** Missing codes as typed, separated by commas. */
  missing: string;
  level: Measurement;
  /** The categories of the scheme, from lowest to highest for an ordinal scale. */
  categories: string[] | null;
  /** The categories in the data. Any other in `categories` was added by the user. */
  found?: string[];
  /** Whether the user said that an ordinal scale is in the right order. */
  orderChecked: boolean;
  settings: Settings;
  /** The coefficient that leads the results and the write-up. */
  lead: Coefficient;
  /** Whether the write-up describes the value in a convention's words. */
  described: boolean;
}

interface Props {
  file: Opened;
  /** What comes before the choices for the file. */
  top: ReactNode;
  choices: Choices;
  problem: string | null;
  busy: boolean;
  onChange: (change: Partial<Choices>) => void;
  onSheet: (sheet: string) => void;
  onCalculate: () => void;
}

export function Setup({ file, top, choices: c, problem, busy, onChange, onSheet, onCalculate }: Props) {
  const id = useId();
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
        {file.kind === 'table' ? (
          <>
            <p className="hint">{plural(file.rows, 'row')} of data.</p>
            {file.notes.map((n) => (
              <p className="note" key={n}>
                {n}
              </p>
            ))}
            <Sheets file={file} onSheet={onSheet} />
            {top}
            {c.shape === 'prism_qda' ? (
              <fieldset>
                <legend>Which passages are the same unit</legend>
                <Radio name={`${id}cut`} checked={!c.overlapping} label="Those that start and end together" hint="For coders who coded whole lines, paragraphs or other set units." onPick={() => onChange({ overlapping: false })} />
                <Radio name={`${id}cut`} checked={c.overlapping} label="Those that overlap" hint="For coders who marked their own passages. A chain of overlapping passages becomes one unit." onPick={() => onChange({ overlapping: true })} />
              </fieldset>
            ) : (
              <>
                <fieldset>
                  <legend>Layout</legend>
                  <Radio name={`${id}shape`} checked={c.shape === 'matrix'} label="One row per unit" hint="Each coder has a column." onPick={() => onChange({ shape: 'matrix', roles: c.roles.map((r) => (r === 'coder' ? 'none' : r)) })} />
                  <Radio name={`${id}shape`} checked={c.shape === 'long'} label="One row per unit and coder" hint="One column names the coder." onPick={() => onChange({ shape: 'long', roles: c.roles.map((r, j) => (r === 'ratings' && c.roles.indexOf('ratings') !== j ? 'none' : r)) })} />
                </fieldset>
                <table className="columns">
                  <caption>What each column holds</caption>
                  <thead>
                    <tr>
                      <th scope="col">Column</th>
                      <th scope="col">Holds</th>
                    </tr>
                  </thead>
                  <tbody>
                    {file.columns.map((name, j) => (
                      <tr key={j}>
                        <th scope="row">
                          {name}
                          <span className="sample">
                            {file.preview
                              .map((r) => r[j])
                              .filter(Boolean)
                              .slice(0, 3)
                              .join(', ')}
                          </span>
                        </th>
                        <td>
                          <select aria-label={`What ${name} holds`} value={c.roles[j]} onChange={(e) => onChange({ roles: assign(c.roles, c.shape, j, e.target.value as Role) })}>
                            {ROLES[c.shape as 'matrix' | 'long'].map((r) => (
                              <option key={r.role} value={r.role}>
                                {r.name}
                              </option>
                            ))}
                          </select>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
                <label className="field">
                  Codes that mean "no rating"
                  <input value={c.missing} placeholder="Such as NA, 99" aria-describedby={`${id}missing`} onChange={(e) => onChange({ missing: e.target.value })} />
                  <span className="hint" id={`${id}missing`}>
                    Separate them with commas. Empty cells always count as no rating.
                  </span>
                </label>
              </>
            )}
            {c.shape !== 'matrix' && (c.coders.length > 2 || c.leaveOut.length > 0) && (
              <fieldset>
                <legend>Coders to compare</legend>
                {c.coders.map((name) => (
                  <label className="check" key={name}>
                    <input type="checkbox" checked={!c.leaveOut.includes(name)} onChange={(e) => onChange({ leaveOut: e.target.checked ? c.leaveOut.filter((x) => x !== name) : [...c.leaveOut, name] })} />
                    <span>{name}</span>
                  </label>
                ))}
              </fieldset>
            )}
          </>
        ) : (
          <p className="hint">
            {plural(file.units, 'unit')} and {plural(file.coders.length, 'coder')}
            {file.sent_by ? `, sent by ${file.sent_by}` : ''}.
          </p>
        )}
        <fieldset>
          <legend>Level of measurement</legend>
          {(Object.keys(LEVELS) as Measurement[]).map((l) => (
            <Radio key={l} name={`${id}level`} checked={c.level === l} label={LEVELS[l].name} hint={LEVELS[l].hint} onPick={() => onChange({ level: l })} />
          ))}
        </fieldset>
        {c.level === 'nominal' && (file.kind === 'table' || file.several) && <SeveralCodes choices={c} fixed={file.kind === 'request'} onChange={onChange} />}
        {(c.level === 'nominal' || c.level === 'ordinal') && <Alike codes={c.found ?? []} joined={c.anyCase} onChange={(anyCase) => onChange({ anyCase })} />}
        {(c.level === 'ordinal' || (c.level === 'nominal' && !c.several)) && c.categories && <Scale key={c.level} ordered={c.level === 'ordinal'} categories={c.categories} found={c.found ?? c.categories} checked={c.level === 'ordinal' && c.categories.length > 2 && (c.orderChecked || orderUnchecked(c)) ? c.orderChecked : null} onCheck={(orderChecked) => onChange({ orderChecked })} onChange={(categories) => onChange({ categories })} />}
        <Precision settings={c.settings} of="units" onChange={(settings) => onChange({ settings })} />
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

export function Sheets({ file, onSheet }: { file: OpenedTable; onSheet: (sheet: string) => void }) {
  if (file.sheets.length < 2) return null;
  return (
    <label className="field">
      Sheet
      <select value={file.sheet ?? ''} onChange={(e) => onSheet(e.target.value)}>
        {file.sheets.map((s) => (
          <option key={s}>{s}</option>
        ))}
      </select>
    </label>
  );
}

/** The interval and the test against a minimum. */
export function Precision({ settings: s, of, onChange }: { settings: Settings; of: string; onChange: (s: Settings) => void }) {
  return (
    <>
      <label className="field">
        Confidence interval
        <select value={s.confidence} onChange={(e) => onChange({ ...s, confidence: Number(e.target.value) })}>
          {[...new Set([0.9, 0.95, 0.99, s.confidence])].sort().map((l) => (
            <option key={l} value={l}>
              {Math.round(l * 1000) / 10}%
            </option>
          ))}
        </select>
        <span className="hint">
          Bootstrap, {plural(s.replications, 'resample')} of {of}.
        </span>
      </label>
      <NumberBox
        label="Test against a minimum"
        placeholder="No test"
        hint="Checks whether agreement is above a number your team chooses, such as 0.7."
        wrong="Type a number above 0 and below 1, such as 0.7."
        value={s.minimum ?? null}
        valid={(v) => v > 0 && v < 1}
        onChange={(minimum) => onChange({ ...s, minimum })}
      />
    </>
  );
}

/** Whether a unit can carry several codes, and how they are compared. */
function SeveralCodes({ choices: c, fixed, onChange }: { choices: Choices; fixed: boolean; onChange: Props['onChange'] }) {
  const id = useId();
  const s = c.several;
  const set = (change: Partial<Several>) => onChange({ several: { separator: '', code: null, ...s, ...change } });
  const codes = c.found ?? [];
  return (
    <fieldset>
      <legend>Several codes on one unit</legend>
      {!fixed && (
        <label className="check">
          <input type="checkbox" checked={s !== null} onChange={(e) => onChange({ several: e.target.checked ? { separator: c.shape === 'matrix' ? ';' : '', code: null } : null })} />
          <span>A unit can carry more than one code</span>
        </label>
      )}
      {s && (
        <>
          {!fixed && c.shape !== 'prism_qda' && (
            <label className="field">
              What separates codes in a cell
              <input value={s.separator} aria-describedby={`${id}sep`} onChange={(e) => set({ separator: e.target.value })} />
              <span className="hint" id={`${id}sep`}>
                Such as ; or |. {c.shape === 'long' && 'Leave it empty when each code has its own row.'}
              </span>
            </label>
          )}
          <Radio name={`${id}how`} checked={s.code === null} label="Compare all the codes as a set" hint="Partial credit when two coders share some of the codes." onPick={() => set({ code: null })} />
          <Radio name={`${id}how`} checked={s.code !== null} label="Compare one code at a time" hint="Whether each coder applied that code or not." onPick={() => codes.length > 0 && set({ code: codes[0] })} />
          {s.code !== null && (
            <label className="field">
              Code
              <select value={s.code} onChange={(e) => set({ code: e.target.value })}>
                {(codes.includes(s.code) ? codes : [s.code, ...codes]).map((x) => (
                  <option key={x}>{x}</option>
                ))}
              </select>
            </label>
          )}
        </>
      )}
    </fieldset>
  );
}

export function Radio({ name, checked, label, hint, onPick }: { name: string; checked: boolean; label: string; hint: string; onPick: () => void }) {
  return (
    <label className="radio">
      <input type="radio" name={name} checked={checked} onChange={onPick} />
      <span>
        {label}
        <span className="hint">{hint}</span>
      </span>
    </label>
  );
}

/** Codes that look the same but for capital letters or spaces, and whether they are one code. */
function Alike({ codes, joined, onChange }: { codes: string[]; joined: boolean; onChange: (joined: boolean) => void }) {
  const groups = lookAlikes(codes);
  if (!joined && groups.length === 0) return null;
  return (
    <fieldset>
      <legend>Codes that look alike</legend>
      {!joined && (
        <p className="note">
          {groups.map((g) => g.map((c) => `"${c}"`).join(' and ')).join('; ')} count as different codes, which lowers agreement.
        </p>
      )}
      <label className="check">
        <input type="checkbox" checked={joined} onChange={(e) => onChange(e.target.checked)} />
        <span>
          Ignore capital letters and extra spaces
          <span className="hint">The spelling used most often stands for all of them. Your file is not changed.</span>
        </span>
      </label>
    </fieldset>
  );
}

/** The categories. An ordinal scale is put in order with buttons, so it works by keyboard. */
function Scale({ ordered, categories, found, checked, onCheck, onChange }: { ordered: boolean; categories: string[]; found: string[]; /** Whether the user said the order is right. Null when it needs no check. */ checked: boolean | null; onCheck: (checked: boolean) => void; onChange: (c: string[]) => void }) {
  const [added, setAdded] = useState('');
  const [said, setSaid] = useState('');
  const move = (i: number, by: number) => {
    const next = [...categories];
    [next[i], next[i + by]] = [next[i + by], next[i]];
    onChange(next);
    setSaid(`${categories[i]} is now ${i + by + 1} of ${next.length}.`);
  };
  const add = () => {
    const name = added.trim();
    if (!name || categories.includes(name)) return;
    onChange([...categories, name]);
    if (ordered) onCheck(false);
    setSaid(`${name} added at the end.`);
    setAdded('');
  };
  const body = (
    <fieldset className="scale">
      <legend className={ordered ? undefined : 'sr'}>{ordered ? 'Order, from lowest to highest' : 'Categories'}</legend>
      <ol>
        {categories.map((name, i) => (
          <li key={name}>
            <span className="name">{name}</span>
            {ordered && (
              <>
                <button type="button" className="small" aria-label={`Move ${name} lower`} aria-disabled={i === 0} onClick={() => i > 0 && move(i, -1)}>
                  ↑
                </button>
                <button type="button" className="small" aria-label={`Move ${name} higher`} aria-disabled={i === categories.length - 1} onClick={() => i < categories.length - 1 && move(i, 1)}>
                  ↓
                </button>
              </>
            )}
            {!found.includes(name) && (
              <button type="button" className="small" aria-label={`Remove ${name}`} onClick={() => onChange(categories.filter((x) => x !== name))}>
                ×
              </button>
            )}
          </li>
        ))}
      </ol>
      {checked !== null && (
        <>
          {!checked && <p className="note">The program cannot know the order of words, so they start in alphabetical order. A wrong order gives a wrong value.</p>}
          <label className="check">
            <input type="checkbox" checked={checked} onChange={(e) => onCheck(e.target.checked)} />
            <span>This order is right</span>
          </label>
        </>
      )}
      <div className="add">
        <input aria-label="A category nobody used" placeholder="A category nobody used" value={added} onChange={(e) => setAdded(e.target.value)} onKeyDown={(e) => e.key === 'Enter' && (e.preventDefault(), add())} />
        <button type="button" className="btn" onClick={add}>
          Add
        </button>
      </div>
      <p className="hint">{ordered ? 'Weighted coefficients count the steps between categories, so include any that nobody used.' : "Gwet's AC1 depends on how many categories the scheme has, so include any that nobody used."}</p>
      <span className="sr" aria-live="polite">
        {said}
      </span>
    </fieldset>
  );
  if (ordered) return body;
  return (
    <details>
      <summary>Categories ({categories.length})</summary>
      {body}
    </details>
  );
}
