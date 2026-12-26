// The results panel: the leading coefficient, every other one, disagreements, the confusion matrix and the write-up.

import { useId, useRef, useState, type KeyboardEvent, type ReactNode, type RefObject } from 'react';
import type { Choices } from './Setup';
import type { Interval, Outcome, Settings } from './types';
import { COEFFICIENTS, commonest, explainWarning, leading, num, percent, plural, show } from './words';

interface Props {
  outcome: Outcome;
  settings: Settings;
  /** The setup has changed since this was computed. */
  stale: boolean;
  lead: Choices['lead'];
  described: boolean;
  heading: RefObject<HTMLHeadingElement | null>;
  onChange: (change: Partial<Choices>) => void;
}

const TABS = ['Summary', 'Disagreements', 'Confusion matrix', 'Write-up'] as const;

export function Results(p: Props) {
  const [tab, setTab] = useState(0);
  const id = useId();
  const buttons = useRef<(HTMLButtonElement | null)[]>([]);
  const onKey = (e: KeyboardEvent) => {
    const to = { ArrowRight: (tab + 1) % TABS.length, ArrowLeft: (tab + TABS.length - 1) % TABS.length, Home: 0, End: TABS.length - 1 }[e.key];
    if (to === undefined) return;
    e.preventDefault();
    setTab(to);
    buttons.current[to]?.focus();
  };
  const r = p.outcome.report;
  const views: ReactNode[] = [<Summary {...p} />, <Disagreements outcome={p.outcome} />, <Confusion outcome={p.outcome} />, <WriteUp {...p} />];
  return (
    <>
      <h2 ref={p.heading} tabIndex={-1}>
        Results
      </h2>
      <p className="hint">
        {plural(r.units, 'unit')}, {plural(r.coders.length, 'coder')}. {plural(r.units_compared, 'unit has', 'units have')} at least two ratings.
      </p>
      {p.stale && (
        <p className="callout warn" role="status">
          The setup has changed. These results are from before the change; calculate again to update them.
        </p>
      )}
      <div className="tabs" role="tablist" aria-label="Results" onKeyDown={onKey}>
        {TABS.map((t, i) => (
          <button key={t} ref={(b) => void (buttons.current[i] = b)} type="button" role="tab" id={`${id}t${i}`} aria-selected={tab === i} aria-controls={`${id}p`} tabIndex={tab === i ? 0 : -1} onClick={() => setTab(i)}>
            {t}
            {i === 1 && ` (${r.disagreements.length.toLocaleString('en-US')})`}
          </button>
        ))}
      </div>
      <div role="tabpanel" id={`${id}p`} aria-labelledby={`${id}t${tab}`} tabIndex={0} className="panel">
        {views[tab]}
      </div>
    </>
  );
}

function range(i: Interval | null, c: Props['lead']) {
  return i ? `${show(c, i.low)} to ${show(c, i.high)}` : '—';
}

function Lead({ outcome, lead, onChange }: Pick<Props, 'outcome' | 'lead' | 'onChange'>) {
  const options = leading(outcome.report.measurement, outcome.report.coders.length);
  return (
    <label className="field inline">
      Main coefficient
      <select value={lead} onChange={(e) => onChange({ lead: e.target.value as Props['lead'] })}>
        {options.map((c) => (
          <option key={c} value={c}>
            {COEFFICIENTS[c].name}
          </option>
        ))}
      </select>
    </label>
  );
}

function Summary({ outcome, settings, lead, onChange }: Props) {
  const r = outcome.report;
  const v = r.values.find((x) => x.coefficient === lead)!;
  const words = outcome.conventions.find((x) => x.coefficient === lead);
  const warning = explainWarning(r);
  const level = `${Math.round(settings.confidence * 1000) / 10}%`;
  const asymptotic = r.values.some((x) => x.asymptotic);
  return (
    <>
      <Lead outcome={outcome} lead={lead} onChange={onChange} />
      <section className="headline" aria-label="Main result">
        <div>
          <div className="big">{num(v.value)}</div>
          <div>{COEFFICIENTS[lead].name}</div>
        </div>
        <div className="beside">
          {v.value === null ? (
            <p>{v.undefined_because}</p>
          ) : (
            <p>
              <b>
                {level} interval: {range(v.bootstrap, lead)}
              </b>
            </p>
          )}
          {words && (
            <p>
              Described as "{words.label}" by the convention of {words.cite}. This is a convention, not a rule.
            </p>
          )}
          <p className="hint">{COEFFICIENTS[lead].about}</p>
        </div>
      </section>
      {warning && (
        <div className="callout warn">
          <b>High agreement, low coefficient.</b> {warning}
        </div>
      )}
      <table className="data">
        <caption>Every coefficient for this data</caption>
        <thead>
          <tr>
            <th scope="col">Coefficient</th>
            <th scope="col">Value</th>
            <th scope="col">{level} bootstrap interval</th>
            {asymptotic && <th scope="col">{level} asymptotic interval</th>}
            <th scope="col">Units used</th>
          </tr>
        </thead>
        <tbody>
          {r.values.map((x) => (
            <tr key={x.coefficient}>
              <th scope="row">
                {COEFFICIENTS[x.coefficient].name}
                <span className="hint">{x.undefined_because ?? COEFFICIENTS[x.coefficient].about}</span>
              </th>
              <td>{show(x.coefficient, x.value)}</td>
              <td>
                {range(x.bootstrap, x.coefficient)}
                {x.undefined_resamples > 0 && <span className="hint">{plural(x.undefined_resamples, 'resample')} left out, where it was undefined.</span>}
              </td>
              {asymptotic && <td>{range(x.asymptotic, x.coefficient)}</td>}
              <td>{x.units.toLocaleString('en-US')}</td>
            </tr>
          ))}
        </tbody>
      </table>
      {r.pairs.length > 1 && (
        <table className="data">
          <caption>Each pair of coders</caption>
          <thead>
            <tr>
              <th scope="col">Coders</th>
              <th scope="col">Units both rated</th>
              <th scope="col">Percent agreement</th>
              {r.pairs[0].kappas.map((k) => (
                <th scope="col" key={k.coefficient}>
                  {COEFFICIENTS[k.coefficient].name}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {r.pairs.map((x) => (
              <tr key={`${x.first}-${x.second}`}>
                <th scope="row">
                  {r.coders[x.first]} and {r.coders[x.second]}
                </th>
                <td>{x.units.toLocaleString('en-US')}</td>
                <td>{percent(x.percent_agreement)}</td>
                {x.kappas.map((k) => (
                  <td key={k.coefficient}>{num(k.value)}</td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </>
  );
}

const PAGE = 200;

function Disagreements({ outcome }: { outcome: Outcome }) {
  const [shown, setShown] = useState(PAGE);
  const r = outcome.report;
  if (r.disagreements.length === 0) return <p>Coders gave the same rating to every unit they both rated.</p>;
  const text = outcome.units.some((u) => u.text);
  return (
    <>
      <div className="wide">
        <table className="data">
          <caption>{plural(r.disagreements.length, 'unit')} where coders differ</caption>
          <thead>
            <tr>
              <th scope="col">Unit</th>
              {text && <th scope="col">Text</th>}
              {r.coders.map((c, i) => (
                <th scope="col" key={i}>
                  {c}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {r.disagreements.slice(0, shown).map((d, i) => (
              <tr key={d.unit}>
                <th scope="row">{outcome.units[i].id}</th>
                {text && <td className="words">{outcome.units[i].text}</td>}
                {d.ratings.map((c, j) => (
                  <td key={j}>{c === null ? <span className="hint">No rating</span> : r.categories[c]}</td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {shown < r.disagreements.length && (
        <button type="button" className="btn" onClick={() => setShown(shown + PAGE)}>
          Show more ({shown.toLocaleString('en-US')} of {r.disagreements.length.toLocaleString('en-US')} shown)
        </button>
      )}
    </>
  );
}

function Confusion({ outcome }: { outcome: Outcome }) {
  const [at, setAt] = useState(0);
  const r = outcome.report;
  const p = r.pairs[at];
  if (p.confusion.length === 0) return <p>A confusion matrix is for categories. This data is {r.measurement}, so see the Disagreements tab instead.</p>;
  const [a, b] = [r.coders[p.first], r.coders[p.second]];
  const most = commonest(p);
  const largest = Math.max(1, ...p.confusion.flat());
  return (
    <>
      {r.pairs.length > 1 && (
        <label className="field inline">
          Coders
          <select value={at} onChange={(e) => setAt(Number(e.target.value))}>
            {r.pairs.map((x, i) => (
              <option key={i} value={i}>
                {r.coders[x.first]} and {r.coders[x.second]}
              </option>
            ))}
          </select>
        </label>
      )}
      <p>
        {most
          ? `The most common mix-up: ${a} chose "${r.categories[most.first]}" where ${b} chose "${r.categories[most.second]}" (${plural(most.units, 'unit')}).`
          : `${a} and ${b} never chose different categories.`}
      </p>
      <div className="wide">
        <table className="data matrix">
          <caption>
            Rows are {a}'s ratings and columns are {b}'s. Units on the diagonal are agreements.
          </caption>
          <thead>
            <tr>
              <th scope="col">
                {a} ↓ {b} →
              </th>
              {r.categories.map((c) => (
                <th scope="col" key={c}>
                  {c}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {p.confusion.map((row, i) => (
              <tr key={i}>
                <th scope="row">{r.categories[i]}</th>
                {row.map((n, j) => (
                  <td key={j} className={i === j ? 'agree' : undefined} style={{ ['--share' as string]: `${Math.round((n / largest) * 55)}%` }}>
                    {n.toLocaleString('en-US')}
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </>
  );
}

function WriteUp({ outcome, lead, described, onChange }: Props) {
  const [said, setSaid] = useState('');
  const p = outcome.paragraphs.find((x) => x.coefficient === lead)!;
  const words = outcome.conventions.find((x) => x.coefficient === lead);
  const result = described ? p.described : p.plain;
  if ('Err' in result) {
    return (
      <>
        <Lead outcome={outcome} lead={lead} onChange={onChange} />
        <p className="callout warn">{result.Err}</p>
      </>
    );
  }
  const reference = described && words ? words.citation : null;
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(reference ? `${result.Ok}\n\n${reference}` : result.Ok);
      setSaid('Copied.');
    } catch {
      setSaid('It could not be copied. Select the text and press Ctrl+C.');
    }
  };
  return (
    <>
      <Lead outcome={outcome} lead={lead} onChange={onChange} />
      <label className="check">
        <input type="checkbox" checked={described} onChange={(e) => onChange({ described: e.target.checked })} />
        Describe the value in words, naming the convention
      </label>
      <blockquote className="paper">
        <p>{result.Ok}</p>
        {reference && (
          <>
            <h3>Reference</h3>
            <p className="hanging">{reference}</p>
          </>
        )}
      </blockquote>
      <button type="button" className="btn" onClick={copy}>
        Copy
      </button>{' '}
      <span role="status">{said}</span>
    </>
  );
}
