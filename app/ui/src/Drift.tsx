// Coder drift: agreement over a window of units that moves along the file.

import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from 'react';
import { Chart, Threshold } from './Rounds';
import type { Coefficient, DriftResult, Mapping } from './types';
import { COEFFICIENTS, num } from './words';

interface Props {
  mapping: Mapping;
  lead: Coefficient;
  /** Units with at least two ratings. */
  compared: number;
  threshold: number | null;
  onThreshold: (v: number | null) => void;
}

export function Drift({ mapping, lead, compared, threshold, onThreshold }: Props) {
  const [size, setSize] = useState(String(Math.min(30, Math.max(10, Math.floor(compared / 3)))));
  const [result, setResult] = useState<DriftResult | string | null>(null);
  useEffect(() => {
    let current = true;
    const n = Number(size);
    if (!size.trim() || !Number.isInteger(n) || n < 1) setResult('Type the size of the window as a whole number, such as 30.');
    else
      invoke<DriftResult>('follow', { ask: { mapping }, coefficient: lead, size: n }).then(
        (r) => current && setResult(r),
        (e) => current && setResult(String(e)),
      );
    return () => {
      current = false;
    };
    // The threshold is kept by the program, which draws it.
  }, [size, lead, threshold, mapping]);

  return (
    <>
      <p>Coders can slowly change how they use a codebook. This follows {COEFFICIENTS[lead].name} over a window of units that moves along the file, so it only means something when the units are in the order they were coded.</p>
      <div className="row drift">
        <label className="field">
          Units in each window
          <input value={size} inputMode="numeric" onChange={(e) => setSize(e.target.value)} />
          <span className="hint">A larger window gives a steadier line but hides short dips.</span>
        </label>
        <Threshold value={threshold} onChange={onThreshold} />
      </div>
      {typeof result === 'string' && (
        <p className="callout warn" role="status">
          {result}
        </p>
      )}
      {result && typeof result !== 'string' && (
        <>
          <p role="status">{result.findings.join(' ')}</p>
          <Chart svg={result.svg} />
          <p className="hint">Neighboring windows share most of their units, and a window this small rises and falls by chance. A dip is a reason to look at those units, not proof of drift.</p>
          <details>
            <summary>Every window as a table</summary>
            <table className="data">
              <caption>{COEFFICIENTS[lead].name} in each window</caption>
              <thead>
                <tr>
                  <th scope="col">Places in the file</th>
                  <th scope="col">First unit</th>
                  <th scope="col">Last unit</th>
                  <th scope="col">Value</th>
                </tr>
              </thead>
              <tbody>
                {result.windows.map((w) => (
                  <tr key={w.from}>
                    <th scope="row">
                      {w.from.toLocaleString('en-US')} to {w.to.toLocaleString('en-US')}
                    </th>
                    <td>{w.first}</td>
                    <td>{w.last}</td>
                    <td>
                      {num(w.value)}
                      {w.below && <span className="flag">Below threshold</span>}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </details>
        </>
      )}
    </>
  );
}
