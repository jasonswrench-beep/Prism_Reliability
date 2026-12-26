// What passes between the window and the program (app/src-tauri/src/main.rs).

export type Measurement = 'nominal' | 'ordinal' | 'interval' | 'ratio';
export type Coefficient = 'percent_agreement' | 'cohen_kappa' | 'kappa_linear' | 'kappa_quadratic' | 'scott_pi' | 'fleiss_kappa'
  | 'krippendorff_alpha' | 'gwet_ac1' | 'gwet_ac2_linear' | 'gwet_ac2_quadratic' | 'icc11' | 'icc21' | 'icc31' | 'icc1k' | 'icc2k' | 'icc3k';

export type Layout = { kind: 'matrix'; coders: number[] } | { kind: 'long'; coder: number; rating: number };

export interface Settings {
  confidence: number;
  replications: number;
  seed: number;
  high_agreement: number;
  low_coefficient: number;
}

export interface Mapping {
  layout: Layout;
  unit: number | null;
  text: number | null;
  agreed: number | null;
  reason: number | null;
  missing: string[];
  measurement: Measurement;
  categories: string[] | null;
  settings: Settings;
}

export interface OpenedTable {
  kind: 'table';
  name: string;
  path: string;
  sheet: string | null;
  sheets: string[];
  columns: string[];
  rows: number;
  preview: string[][];
  notes: string[];
  suggestion: Mapping;
}

export interface OpenedRequest {
  kind: 'request';
  name: string;
  sent_by: string | null;
  measurement: Measurement;
  coders: string[];
  units: number;
  categories: string[] | null;
  settings: Settings;
}

export type Opened = OpenedTable | OpenedRequest;

export interface Interval {
  low: number;
  high: number;
}

export interface Value {
  coefficient: Coefficient;
  value: number | null;
  undefined_because: string | null;
  units: number;
  bootstrap: Interval | null;
  undefined_resamples: number;
  /** From the asymptotic standard error for a kappa, or the F distribution for an intraclass correlation. */
  formula: Interval | null;
  standard_error: number | null;
}

export interface Pair {
  first: number;
  second: number;
  units: number;
  percent_agreement: number | null;
  kappas: { coefficient: Coefficient; value: number | null }[];
  confusion: number[][];
}

export interface Report {
  version: string;
  measurement: Measurement;
  coders: string[];
  categories: string[];
  units: number;
  units_compared: number;
  values: Value[];
  by_category: { category: number; ratings: number; specific_agreement: number | null; alpha: number | null; bootstrap: Interval | null }[];
  pairs: Pair[];
  disagreements: { unit: number; ratings: (number | null)[] }[];
  warning: null | {
    percent_agreement: number;
    low: Coefficient[];
    largest_category: number;
    largest_share: number;
    coder_bias: number;
    causes: ('skewed_categories' | 'coder_bias')[];
  };
}

type Result = { Ok: string } | { Err: string };

/** The code a team agreed on for a unit, and why. Empty where nothing was entered. */
export interface Resolution {
  code: string;
  reason: string;
}

export interface Needed {
  units: number;
  in_rarest: number;
}

export interface UnitList {
  name: string;
  path: string;
  sheet: string | null;
  sheets: string[];
  rows: number;
  notes: string[];
}

export interface Outcome {
  report: Report;
  units: { id: string; text: string | null; resolution: Resolution }[];
  conventions: { coefficient: Coefficient; label: string; cite: string; citation: string }[];
  paragraphs: { coefficient: Coefficient; plain: Result; described: Result }[];
}
