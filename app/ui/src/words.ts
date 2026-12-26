// The words and number formats the screens share.

import type { Coefficient, Measurement, Pair, Report } from './types';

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
};

/** The coefficients that can lead a write-up, for a level and number of coders. The first is the default. */
export function leading(level: Measurement, coders: number): Coefficient[] {
  const two = coders === 2;
  if (level === 'nominal') return two ? ['krippendorff_alpha', 'cohen_kappa', 'scott_pi'] : ['krippendorff_alpha', 'fleiss_kappa'];
  if (level === 'ordinal' && two) return ['krippendorff_alpha', 'kappa_linear', 'kappa_quadratic'];
  return ['krippendorff_alpha'];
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

/** Why percent agreement is high while a corrected coefficient is low. */
export function explainWarning(r: Report): string | null {
  const w = r.warning;
  if (!w) return null;
  const names = w.low.map((c) => COEFFICIENTS[c].name);
  const list = names.length > 1 ? `${names.slice(0, -1).join(', ')} and ${names.at(-1)}` : names[0];
  const causes = w.causes.map((c) =>
    c === 'skewed_categories'
      ? `"${r.categories[w.largest_category]}" holds ${percent(w.largest_share)} of all ratings, so coders would often agree by chance alone.`
      : `Coders used the categories at different rates (a difference of up to ${percent(w.coder_bias)}), which points to different readings of the codebook.`,
  );
  return `Percent agreement is ${percent(w.percent_agreement)}, but ${list} ${names.length > 1 ? 'are' : 'is'} low. ${causes.join(' ')}`;
}
