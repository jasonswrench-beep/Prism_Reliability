// The words and number formats the screens share.

import type { Coefficient, Interval, Measure, Measurement, Pair, Report, Value } from './types';

export const LEVELS: Record<Measurement, { name: string; hint: string }> = {
  nominal: { name: 'Nominal', hint: 'Categories with no order, such as themes or topics.' },
  ordinal: { name: 'Ordinal', hint: 'Categories in order, such as low, medium and high.' },
  interval: { name: 'Interval', hint: 'Numbers where equal steps mean equal differences, such as a rating averaged over items.' },
  ratio: { name: 'Ratio', hint: 'Numbers with a true zero, such as counts or seconds.' },
};

export const COEFFICIENTS: Record<Coefficient, { name: string; about: string }> = {
  percent_agreement: {
    name: 'Percent agreement',
    about: 'How often coders gave the same rating, averaged over pairs of coders. It ignores agreement that would happen by chance, so report it beside another coefficient.',
  },
  cohen_kappa: {
    name: "Cohen's kappa",
    about: 'Agreement between two coders beyond chance, where chance comes from how often each coder used each category. Use it for two coders and categories with no order.',
  },
  kappa_linear: {
    name: 'Weighted kappa (linear)',
    about: 'Kappa for ordered categories. A disagreement counts in proportion to how many steps apart the two ratings are.',
  },
  kappa_quadratic: {
    name: 'Weighted kappa (quadratic)',
    about: 'Kappa for ordered categories. Large disagreements count much more than near misses, so it is often higher than linear kappa.',
  },
  scott_pi: {
    name: "Scott's pi",
    about: 'Agreement between two coders beyond chance, where both coders are assumed to use the categories at the same rates.',
  },
  fleiss_kappa: {
    name: "Fleiss' kappa",
    about: 'Agreement beyond chance among three or more coders. It uses only the units that every coder rated.',
  },
  krippendorff_alpha: {
    name: "Krippendorff's alpha",
    about: 'Agreement beyond chance for any number of coders and any level of measurement. It uses every unit with at least two ratings, so missing ratings are allowed.',
  },
  alpha_masi: {
    name: "Krippendorff's alpha for sets (MASI)",
    about: 'Agreement beyond chance when a unit can carry several codes. Sets that share codes get partial credit, and more when one set holds all of the other.',
  },
  alpha_jaccard: {
    name: "Krippendorff's alpha for sets (Jaccard)",
    about: 'Agreement beyond chance when a unit can carry several codes. Credit is the share of the codes in either set that are in both.',
  },
  pearson: {
    name: "Pearson's correlation",
    about: 'Association, not agreement. It stays high when one coder rates every unit higher than the other, so report it only beside another coefficient.',
  },
  spearman: {
    name: "Spearman's correlation",
    about: 'Association between the order the two coders put the units in. It is not agreement, so report it only beside another coefficient.',
  },
  gwet_ac1: {
    name: "Gwet's AC1",
    about: 'Agreement beyond chance for any number of coders. It holds steady when one category covers most units, where kappa and alpha can drop sharply. It counts every category listed in the setup, used or not.',
  },
  gwet_ac2_linear: {
    name: "Gwet's AC2 (linear)",
    about: "Gwet's coefficient for ordered categories. A disagreement counts in proportion to how many steps apart the ratings are.",
  },
  gwet_ac2_quadratic: {
    name: "Gwet's AC2 (quadratic)",
    about: "Gwet's coefficient for ordered categories. Large disagreements count much more than near misses.",
  },
  icc11: {
    name: 'ICC(1,1): one-way random, single rater',
    about: 'How far one rating can be trusted when each unit was rated by different people.',
  },
  icc21: {
    name: 'ICC(2,1): two-way random, absolute agreement, single rater',
    about: 'How closely single ratings match when the same raters rated every unit and stand for other raters like them. A rater who scores everyone higher counts as disagreeing.',
  },
  icc31: {
    name: 'ICC(3,1): two-way mixed, consistency, single rater',
    about: 'How consistently single ratings order the units when these raters are the only ones of interest. A rater who scores everyone higher does not lower it.',
  },
  icc1k: {
    name: 'ICC(1,k): one-way random, average of raters',
    about: 'As ICC(1,1), for the average of all the ratings of a unit. Use it only when that average is what you analyze.',
  },
  icc2k: {
    name: 'ICC(2,k): two-way random, absolute agreement, average of raters',
    about: 'As ICC(2,1), for the average of all the raters. Use it only when that average is what you analyze.',
  },
  icc3k: {
    name: 'ICC(3,k): two-way mixed, consistency, average of raters',
    about: 'As ICC(3,1), for the average of all the raters. Use it only when that average is what you analyze.',
  },
};

export const MEASURES: Record<Measure, { name: string; symbol: string; about: string }> = {
  overall: {
    name: 'Alpha for passages and their codes',
    symbol: 'uα',
    about: 'Whether coders marked the same stretches and gave them the same codes, over the whole length of each document.',
  },
  marking: {
    name: 'Alpha for what was marked',
    symbol: '|uα',
    about: 'Whether coders marked the same stretches, whatever codes they gave them.',
  },
  coding: {
    name: 'Alpha for the codes where both marked',
    symbol: 'cuα',
    about: 'Whether coders gave the same codes, looking only at stretches that two of them marked.',
  },
};

const isIcc = (c: Coefficient) => c.startsWith('icc');

/** The interval to report: the F-based one for an intraclass correlation, and the bootstrap one for the rest. */
export const reported = (v: Value): Interval | null => (isIcc(v.coefficient) ? (v.formula ?? v.bootstrap) : v.bootstrap);

/** The coefficients that can lead a write-up, for a level and number of coders. The first is the default. */
export function leading(level: Measurement, coders: number, several = false): Coefficient[] {
  if (several) return ['alpha_masi', 'alpha_jaccard'];
  const two = coders === 2;
  if (level === 'nominal') return two ? ['krippendorff_alpha', 'cohen_kappa', 'scott_pi', 'gwet_ac1'] : ['krippendorff_alpha', 'fleiss_kappa', 'gwet_ac1'];
  if (level === 'ordinal') return ['krippendorff_alpha', ...(two ? (['kappa_linear', 'kappa_quadratic'] as const) : []), 'gwet_ac2_linear', 'gwet_ac2_quadratic'];
  return ['krippendorff_alpha', 'icc21', 'icc2k', 'icc31', 'icc3k', 'icc11', 'icc1k'];
}

/** Three decimals on screen, with a true minus sign. */
export function num(x: number | null): string {
  if (x === null) return 'Undefined';
  const s = x.toFixed(3);
  return s === '-0.000' ? '0.000' : s.replace('-', '−');
}

export const percent = (x: number | null) => (x === null ? 'Undefined' : `${(x * 100).toFixed(1)}%`);

export const show = (c: Coefficient, x: number | null) => (c === 'percent_agreement' ? percent(x) : num(x));

export const plural = (n: number, one: string, many = `${one}s`) => `${n.toLocaleString('en-US')} ${n === 1 ? one : many}`;

/** The two different categories a pair of coders mixed up most often, or null when they never did. */
export function commonest(p: Pair): { first: number; second: number; units: number } | null {
  let best: { first: number; second: number; units: number } | null = null;
  p.confusion.forEach((row, first) =>
    row.forEach((units, second) => {
      if (first !== second && units > (best?.units ?? 0)) best = { first, second, units };
    }),
  );
  return best;
}

/** The category told apart from the rest least well, or null when none stands out. */
export function weakest(r: Report): Report['by_category'][number] | null {
  const known = r.by_category.filter((c) => c.alpha !== null).sort((a, b) => a.alpha! - b.alpha!);
  return known.length > 1 && known[1].alpha! - known[0].alpha! > 1e-9 ? known[0] : null;
}

/** Percentages typed with commas, as shares of 1. Null when one of them is not a number. */
export function sharesFrom(typed: string): number[] | null {
  const parts = typed.split(',').map((s) => s.replace('%', '').trim()).filter(Boolean).map(Number);
  return parts.length > 0 && parts.every(Number.isFinite) ? parts.map((x) => x / 100) : null;
}

/** Each category's share of the ratings, as percentages to put in the planner. Unused categories are left out. Codes that
 * can share a unit have no such shares. */
export function sharesIn(r: Report): string | null {
  if (r.several || r.code) return null;
  const used = r.by_category.map((c) => c.ratings).filter((n) => n > 0);
  const all = used.reduce((a, b) => a + b, 0);
  return used.length > 1 ? used.map((n) => String(Math.round((n / all) * 1000) / 10)).join(', ') : null;
}

/** A change, with its sign. */
export const signed = (x: number) => (x > 0 && num(x) !== '0.000' ? `+${num(x)}` : num(x));

/** Today here, as 2026-12-26. */
export function today(): string {
  const d = new Date();
  return [d.getFullYear(), d.getMonth() + 1, d.getDate()].map((n) => String(n).padStart(2, '0')).join('-');
}

/** The codes typed for a unit that nobody used, which may be misspelled. */
export const unknown = (typed: string, codes: string[]): string[] =>
  typed.split(';').map((c) => c.trim()).filter((c) => c && c !== 'No code' && !codes.includes(c));

/** A name to suggest in a save window. Names can come from a project someone else made, and one written as a path would make
 *  the window open that folder, even one on another computer. */
export const asFileName = (name: string, otherwise: string) => name.replace(/[\\/:*?"<>|\u0000-\u001f]/g, ' ').trim() || otherwise;

/** Codes that differ only in capital letters or spaces, in groups, such as Cost and cost. */
export function lookAlikes(codes: string[]): string[][] {
  const groups = new Map<string, string[]>();
  for (const c of codes) {
    const plain = c.trim().replace(/\s+/g, ' ').toLowerCase();
    groups.set(plain, [...(groups.get(plain) ?? []), c]);
  }
  return [...groups.values()].filter((g) => g.length > 1);
}

/**
 * Whether an ordinal scale is still in the order the program gave it, which the user has not said is right. Numbers are
 * already in order, and with two categories the order changes nothing.
 */
export function orderUnchecked(c: { level: string; categories: string[] | null; orderChecked: boolean }): boolean {
  return c.level === 'ordinal' && !c.orderChecked && (c.categories?.length ?? 0) > 2 && c.categories!.some((x) => !x.trim() || Number.isNaN(Number(x)));
}
