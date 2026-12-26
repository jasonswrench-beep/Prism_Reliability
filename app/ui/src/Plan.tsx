// The planner: how many units two coders should both code, and a random sample of that many.

import { invoke } from '@tauri-apps/api/core';
import { open as chooseFile, save as chooseWhere } from '@tauri-apps/plugin-dialog';
import { useEffect, useId, useState } from 'react';
import type { Needed, UnitList } from './types';
import { plural, sharesFrom } from './words';

interface Props {
  /** The category shares of the open data as percentages, when there are results to take them from. */
  found: string | null;
}

export function Plan({ found }: Props) {
  const id = useId();
  const [expected, setExpected] = useState('0.70');
  const [width, setWidth] = useState('0.20');
  const [confidence, setConfidence] = useState(0.95);
  const [shares, setShares] = useState('50, 50');
  const [needed, setNeeded] = useState<Needed | string | null>(null);

  const [list, setList] = useState<UnitList | null>(null);
  const [size, setSize] = useState<string | null>(null);
  const [seed, setSeed] = useState('20261226');
  const [said, setSaid] = useState<{ text: string; bad: boolean } | null>(null);

  useEffect(() => {
    let current = true;
    const numbers = [Number(expected || NaN), Number(width || NaN)];
    const parts = sharesFrom(shares);
    if (numbers.some(Number.isNaN)) setNeeded('Type the expected coefficient and the width as numbers, such as 0.70 and 0.20.');
    else if (!parts) setNeeded('Type each category\'s share as a percentage, separated by commas, such as 60, 30, 10.');
    else
      invoke<Needed>('units_needed', { plan: { expected: numbers[0], width: numbers[1], confidence, shares: parts } }).then(
        (n) => current && setNeeded(n),
        (e) => current && setNeeded(String(e)),
      );
    return () => {
      current = false;
    };
  }, [expected, width, confidence, shares]);

  const units = needed && typeof needed !== 'string' ? needed.units : null;
  const draw = size ?? (units && list ? String(Math.min(units, list.rows)) : '');

  const openList = async (path: string, sheet: string | null) => {
    try {
      setList(await invoke<UnitList>('open_list', { path, sheet }));
      setSize(null);
      setSaid(null);
    } catch (e) {
      setSaid({ text: String(e), bad: true });
    }
  };
  const pick = async () => {
    const path = await chooseFile({ title: 'Choose a list of units', multiple: false, filters: [{ name: 'List of units', extensions: ['csv', 'tsv', 'txt', 'xlsx', 'xlsm'] }] });
    if (path) await openList(path, null);
  };
  const saveSample = async () => {
    const [n, s] = [Number(draw), Number(seed)];
    if (!Number.isInteger(n) || n < 1 || n > list!.rows) return setSaid({ text: `Choose a whole number of units from 1 to ${list!.rows.toLocaleString('en-US')}.`, bad: true });
    if (!seed.trim() || !Number.isSafeInteger(s) || s < 0) return setSaid({ text: 'The seed must be a whole number, 0 or above.', bad: true });
    const path = await chooseWhere({ title: 'Save the random sample', defaultPath: 'units to double-code.csv', filters: [{ name: 'CSV file', extensions: ['csv'] }] });
    if (!path) return;
    try {
      await invoke('save_sample', { path, size: n, seed: s });
      setSaid({ text: `Saved ${n.toLocaleString('en-US')} of ${plural(list!.rows, 'unit')}, drawn at random with seed ${s}.`, bad: false });
    } catch (e) {
      setSaid({ text: String(e), bad: true });
    }
  };

  return (
    <main className="plan">
      <h2>Plan a reliability check</h2>
      <section aria-labelledby={`${id}a`}>
        <h3 id={`${id}a`}>How many units should two coders both code?</h3>
        <div className="row">
          <label className="field">
            Expected coefficient
            <input value={expected} inputMode="decimal" onChange={(e) => setExpected(e.target.value)} />
          </label>
          <label className="field">
            Interval width
            <input value={width} inputMode="decimal" aria-describedby={`${id}w`} onChange={(e) => setWidth(e.target.value)} />
          </label>
          <label className="field">
            Confidence interval
            <select value={confidence} onChange={(e) => setConfidence(Number(e.target.value))}>
              {[0.9, 0.95, 0.99].map((l) => (
                <option key={l} value={l}>
                  {Math.round(l * 100)}%
                </option>
              ))}
            </select>
          </label>
        </div>
        <p className="hint" id={`${id}w`}>
          The width runs from the low limit to the high one: 0.20 is about 0.10 on each side.
        </p>
        <label className="field">
          Expected share of each category, in percent
          <input value={shares} aria-describedby={`${id}s`} onChange={(e) => setShares(e.target.value)} />
        </label>
        <p className="hint" id={`${id}s`}>
          Separate them with commas. When one category holds most units, more units are needed.
        </p>
        {found && (
          <button type="button" className="btn" onClick={() => setShares(found)}>
            Use the shares in the open data
          </button>
        )}
        <div role="status">
          {typeof needed === 'string' && <p className="callout warn">{needed}</p>}
          {needed && typeof needed !== 'string' && (
            <div className="headline">
              <div>
                <div className="big">{needed.units.toLocaleString('en-US')}</div>
                <div>{needed.units === 1 ? 'unit' : 'units'} to double-code</div>
              </div>
              <div className="beside">
                <p>Expect about {plural(Math.round(needed.in_rarest), 'unit')} in the rarest category.</p>
                <p className="hint">
                  For categories with no order and two coders. It serves Cohen's kappa, Scott's pi and Krippendorff's alpha when both coders use the categories at similar rates. It is a large-sample estimate, so treat a small number as rough.
                </p>
              </div>
            </div>
          )}
        </div>
      </section>
      <section aria-labelledby={`${id}b`}>
        <h3 id={`${id}b`}>Which units?</h3>
        <p>Draw them at random from your full list, a CSV or Excel file with one row per unit.</p>
        <p>
          <button type="button" className="btn" onClick={pick}>
            Choose the list…
          </button>{' '}
          {list && `${list.name}: ${plural(list.rows, 'unit')}.`}
        </p>
        {list && (
          <>
            {list.notes.map((n) => (
              <p className="note" key={n}>
                {n}
              </p>
            ))}
            {units !== null && units > list.rows && <p className="callout warn">The list has fewer units than the {units.toLocaleString('en-US')} planned. Even coding all of them will give a wider interval.</p>}
            <div className="row">
              {list.sheets.length > 1 && (
                <label className="field">
                  Sheet
                  <select value={list.sheet ?? ''} onChange={(e) => openList(list.path, e.target.value)}>
                    {list.sheets.map((s) => (
                      <option key={s}>{s}</option>
                    ))}
                  </select>
                </label>
              )}
              <label className="field">
                Units to draw
                <input value={draw} inputMode="numeric" onChange={(e) => setSize(e.target.value)} />
              </label>
              <label className="field">
                Seed
                <input value={seed} inputMode="numeric" aria-describedby={`${id}seed`} onChange={(e) => setSeed(e.target.value)} />
              </label>
            </div>
            <p className="hint" id={`${id}seed`}>
              The same list, number and seed always give the same sample, so you can report the seed.
            </p>
            <button type="button" className="btn primary" onClick={saveSample}>
              Save the sample…
            </button>
          </>
        )}
        <p role="status" className={said?.bad ? 'problem' : undefined}>
          {said?.text}
        </p>
      </section>
    </main>
  );
}
