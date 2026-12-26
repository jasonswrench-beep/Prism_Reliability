// The results panel: the leading coefficient, every other one, disagreements, the confusion matrix and the write-up.

import { useId, useRef, useState, type KeyboardEvent, type ReactNode, type RefObject } from 'react';
import { Drift } from './Drift';
import type { Choices } from './Setup';
import type { Interval, Mapping, Outcome, Resolution, Settings } from './types';
import { COEFFICIENTS, commonest, leading, num, percent, plural, reported, show, unknown, weakest } from './words';

interface Props {
  outcome: Outcome;
  mapping: Mapping;
  /** The setup has changed since this was computed. */
  stale: boolean;
  lead: Choices['lead'];
  described: boolean;
  heading: RefObject<HTMLHeadingElement | null>;
  onChange: (change: Partial<Choices>) => void;
  /** What the team decided for each disagreement, in the report's order. */
  resolutions: Resolution[];
  unsaved: boolean;
  /** Where the agreed codes were last saved. */
  saved: string;
  onResolve: (place: number, r: Resolution) => void;
  onSave: () => void;
  /** Below this a value is flagged, for the whole project. */
  threshold: number | null;
  onThreshold: (v: number | null) => void;
  /** Buttons that keep these results. */
  actions: ReactNode;
}

const TABS = ['Summary', 'Categories', 'Disagreements', 'Confusion matrix', 'Drift', 'Write-up'] as const;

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
  const views: ReactNode[] = [<Summary {...p} />, <Categories outcome={p.outcome} settings={p.mapping.settings} />, <Disagreements {...p} />, <Confusion outcome={p.outcome} />, <Drift mapping={p.mapping} lead={p.lead} compared={r.units_compared} threshold={p.threshold} onThreshold={p.onThreshold} />, <WriteUp {...p} />];
  return (
    <>
      <div className="title">
        <h2 ref={p.heading} tabIndex={-1}>
          Results
        </h2>
        {p.actions}
      </div>
      <p className="hint">
        {r.code !== null && `The code "${r.code}", as applied or not applied. `}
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
            {t === 'Disagreements' && ` (${r.disagreements.length.toLocaleString('en-US')})`}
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
  const options = leading(outcome.report.measurement, outcome.report.coders.length, outcome.report.several);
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

function Summary({ outcome, mapping: { settings }, lead, onChange }: Props) {
  const r = outcome.report;
  const v = r.values.find((x) => x.coefficient === lead)!;
  const words = outcome.conventions.find((x) => x.coefficient === lead);
  const warning = outcome.caution;
  const level = `${Math.round(settings.confidence * 1000) / 10}%`;
  const formula = r.values.some((x) => x.formula);
  const minimum = settings.minimum ?? null;
  const tested = (c: typeof lead) => outcome.tested.find((x) => x.coefficient === c);
  const test = tested(lead);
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
                {level} interval: {range(reported(v), lead)}
              </b>
            </p>
          )}
          {minimum !== null && v.value !== null && (
            <p>
              {test ? (
                <>
                  {test.above ? 'Above' : 'Not shown to be above'} your minimum of {minimum}: {test.result}.
                </>
              ) : (
                `It could not be tested against your minimum of ${minimum}: the ratings match too closely to say how far the value could move.`
              )}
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
            {formula && (
              <th scope="col">
                {level} {r.by_category.length > 0 ? 'asymptotic' : 'formula'} interval
                {r.by_category.length === 0 && <span className="hint">From the F distribution, or Fisher's z for Pearson's correlation.</span>}
              </th>
            )}
            {minimum !== null && (
              <th scope="col">
                Above {minimum}
                <span className="hint">One-sided test at the {Math.round((1 - settings.confidence) * 1000) / 1000} level.</span>
              </th>
            )}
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
              {formula && <td>{range(x.formula, x.coefficient)}</td>}
              {minimum !== null && <td>{tested(x.coefficient) ? <Tested {...tested(x.coefficient)!} /> : '—'}</td>}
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
              {r.pairs[0].values.map((k) => (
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
                {x.values.map((k) => (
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

const Tested = ({ above, result }: Outcome['tested'][number]) => (
  <>
    {above ? 'Yes' : 'Not shown'}
    <span className="hint">{result}</span>
  </>
);

function Categories({ outcome, settings }: { outcome: Outcome; settings: Settings }) {
  const r = outcome.report;
  if (r.by_category.length === 0) return <p>This view is for categories. This data is {r.measurement}, so see the Summary tab instead.</p>;
  const weak = weakest(r);
  return (
    <>
      <p>
        {r.several || r.code !== null ? 'Each code is taken alone, as applied or not applied,' : 'Each category is compared with all the others taken together,'} so you can see which codes need a clearer definition.
        {weak && ` The least reliable one is "${r.codes[weak.category]}", with an alpha of ${num(weak.alpha)}.`}
      </p>
      <table className="data">
        <caption>Reliability of each category</caption>
        <thead>
          <tr>
            <th scope="col">Category</th>
            <th scope="col">Ratings</th>
            <th scope="col">
              Matched by another coder
              <span className="hint">When a coder chose it, how often another coder of that unit did too.</span>
            </th>
            <th scope="col">
              Krippendorff's alpha
              <span className="hint">{r.several || r.code !== null ? 'This code, applied or not.' : 'This category against the rest.'}</span>
            </th>
            <th scope="col">{Math.round(settings.confidence * 1000) / 10}% bootstrap interval</th>
          </tr>
        </thead>
        <tbody>
          {r.by_category.map((c) => (
            <tr key={c.category}>
              <th scope="row">{r.codes[c.category]}</th>
              <td>{c.ratings.toLocaleString('en-US')}</td>
              <td>{c.specific_agreement === null ? '—' : percent(c.specific_agreement)}</td>
              <td>{num(c.alpha)}</td>
              <td>{range(c.bootstrap, 'krippendorff_alpha')}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </>
  );
}

const PAGE = 200;

/** The units where coders differ, with room for the code the team agrees on. The original ratings stay as they are. */
function Disagreements({ outcome, resolutions, unsaved, saved, onResolve, onSave }: Props) {
  const [shown, setShown] = useState(PAGE);
  const list = useId();
  const r = outcome.report;
  // An agreed code is for the whole unit, so one code alone has nowhere to record it.
  const whole = r.code === null;
  if (r.disagreements.length === 0) return <p>Coders gave the same rating to every unit they both rated.</p>;
  const text = outcome.units.some((u) => u.text);
  const categorical = r.by_category.length > 0;
  const decided = resolutions.filter((x) => x.code).length;
  return (
    <>
      {whole ? <p>Discuss each unit, then record {r.several ? 'the codes you agree on, separated by semicolons,' : 'the code you agree on'} and why. The coders' own ratings are kept, and the coefficients always come from them.</p> : <p>These units differ on whether "{r.code}" applies. To record agreed codes, compare all the codes as a set.</p>}
      {r.several && (
        <datalist id={list}>
          {r.categories.map((c) => (
            <option key={c} value={c} />
          ))}
        </datalist>
      )}
      {whole && (
        <div className="saving">
          <button type="button" className="btn primary" onClick={onSave}>
            Save agreed codes…
          </button>
          <span role="status">
            {decided.toLocaleString('en-US')} of {r.disagreements.length.toLocaleString('en-US')} resolved.{unsaved ? ' Not saved yet.' : ''} {saved}
          </span>
        </div>
      )}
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
              {whole && (
                <>
                  <th scope="col">{r.several ? 'Agreed codes' : 'Agreed code'}</th>
                  <th scope="col">Reason</th>
                </>
              )}
            </tr>
          </thead>
          <tbody>
            {r.disagreements.slice(0, shown).map((d, i) => {
              const { id } = outcome.units[i];
              const now = resolutions[i];
              const options = now.code && !r.categories.includes(now.code) ? [...r.categories, now.code] : r.categories;
              return (
                <tr key={d.unit}>
                  <th scope="row">{id}</th>
                  {text && <td className="words">{outcome.units[i].text}</td>}
                  {d.ratings.map((c, j) => (
                    <td key={j}>{c === null ? <span className="hint">No rating</span> : r.categories[c]}</td>
                  ))}
                  {whole && (
                    <>
                      <td className="agreed">
                        {r.several ? (
                          <>
                            <input aria-label={`Agreed codes for unit ${id}`} list={list} value={now.code} onChange={(e) => onResolve(i, { ...now, code: e.target.value })} />
                            {unknown(now.code, r.codes).length > 0 && <span className="hint">Not used in the data: {unknown(now.code, r.codes).join(', ')}</span>}
                          </>
                        ) : categorical ? (
                          <select aria-label={`Agreed code for unit ${id}`} value={now.code} onChange={(e) => onResolve(i, { ...now, code: e.target.value })}>
                            <option value="">Not decided</option>
                            {options.map((c) => (
                              <option key={c}>{c}</option>
                            ))}
                          </select>
                        ) : (
                          <input aria-label={`Agreed rating for unit ${id}`} inputMode="decimal" value={now.code} onChange={(e) => onResolve(i, { ...now, code: e.target.value })} />
                        )}
                      </td>
                      <td className="reason">
                        <input aria-label={`Reason for unit ${id}`} value={now.reason} onChange={(e) => onResolve(i, { ...now, reason: e.target.value })} />
                      </td>
                    </>
                  )}
                </tr>
              );
            })}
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
  if (r.several) return <p>Units here can carry several codes, so there is no single code to put in a row or column. See the Categories tab, or compare one code at a time.</p>;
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
      <p>{most ? `The most common mix-up: ${a} chose "${r.categories[most.first]}" where ${b} chose "${r.categories[most.second]}" (${plural(most.units, 'unit')}).` : `${a} and ${b} never chose different categories.`}</p>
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
