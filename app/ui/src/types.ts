// What passes between the window and the program (app/src-tauri/src/main.rs).

export type Measurement = 'nominal' | 'ordinal' | 'interval' | 'ratio';
export type Coefficient = 'percent_agreement' | 'cohen_kappa' | 'kappa_linear' | 'kappa_quadratic' | 'scott_pi' | 'fleiss_kappa'
  | 'krippendorff_alpha' | 'gwet_ac1' | 'gwet_ac2_linear' | 'gwet_ac2_quadratic' | 'icc11' | 'icc21' | 'icc31' | 'icc1k' | 'icc2k' | 'icc3k'
  | 'alpha_masi' | 'alpha_jaccard' | 'pearson' | 'spearman';

export type Layout = { kind: 'matrix'; coders: number[] } | { kind: 'long'; coder: number; rating: number } | { kind: 'prism_qda'; overlapping: boolean };

/** Set when a unit can carry several codes. Without a code, all of a unit's codes are compared as a set. */
export interface Several {
  separator: string;
  code: string | null;
}

export interface Settings {
  confidence: number;
  replications: number;
  seed: number;
  high_agreement: number;
  low_coefficient: number;
  /** Test whether agreement is above this. Not a number while what was typed cannot be used. */
  minimum?: number | null;
}

export interface Mapping {
  layout: Layout;
  unit: number | null;
  text: number | null;
  agreed: number | null;
  reason: number | null;
  several: Several | null;
  leave_out: string[];
  /** Codes that differ only in capital letters or spaces are the same code. */
  any_case?: boolean;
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
  positions: Positions;
  /** Whether the file seems to say where passages start and end. */
  places: boolean;
}

export interface OpenedRequest {
  kind: 'request';
  name: string;
  sent_by: string | null;
  measurement: Measurement;
  coders: string[];
  units: number;
  categories: string[] | null;
  several: boolean;
  code: string | null;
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
  /** From the asymptotic standard error for a kappa, or the F distribution for an intraclass correlation, or Fisher's z for Pearson's. */
  formula: Interval | null;
  standard_error: number | null;
}

export interface Pair {
  first: number;
  second: number;
  units: number;
  percent_agreement: number | null;
  values: { coefficient: Coefficient; value: number | null }[];
  confusion: number[][];
}

export interface Report {
  version: string;
  measurement: Measurement;
  coders: string[];
  categories: string[];
  /** The codes in `by_category`: the categories, except where units carry several codes. */
  codes: string[];
  /** Each category is a set of codes. */
  several: boolean;
  /** The one code this report is about, when codes are taken one at a time. */
  code: string | null;
  units: number;
  units_compared: number;
  values: Value[];
  by_category: { category: number; ratings: number; specific_agreement: number | null; alpha: number | null; bootstrap: Interval | null }[];
  pairs: Pair[];
  disagreements: { unit: number; ratings: (number | null)[] }[];
}

type Result<T = string> = { Ok: T } | { Err: string };

export interface Found {
  categories: Result<string[]>;
  /** Every coder that rows name, those left out included. Empty where each coder has a column. */
  coders: string[];
}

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

/** What the team says about a round. The date is as 2026-12-26, or empty. */
export interface Details {
  name: string;
  date: string;
  codebook: string;
  note: string;
}

/** The open results as a round. `decided` is by the unit's place. */
export interface Keep {
  details: Details;
  mapping: Mapping;
  decided: Record<number, Resolution>;
  lead: Coefficient;
  described: boolean;
}

export interface Log {
  coefficient: Coefficient;
  options: Coefficient[];
  rows: { value: number | null; interval: Interval | null; confidence: number; percent_agreement: number | null; units: number; change: number | null; below: boolean }[];
  changes: string[];
  cautions: string[];
  codes: { name: string; alphas: (number | null)[] }[];
  svg: string;
}

export interface ProjectView {
  threshold: number | null;
  rounds: (Details & { file: string; coders: string[]; units: number })[];
  passages: (Details & { file: string; coders: string[]; documents: number; confidence: number; values: PassageValue[] })[];
  /** Null until there is a round. */
  log: Log | null;
}

export interface OpenedRound {
  file: Opened;
  mapping: Mapping;
  outcome: Outcome;
  decided: Record<string, Resolution>;
  lead: Coefficient;
  described: boolean;
}

export interface DriftResult {
  windows: { first: string; last: string; from: number; to: number; value: number | null; below: boolean }[];
  findings: string[];
  svg: string;
}

export interface Outcome {
  report: Report;
  /** Why percent agreement is high while a corrected coefficient is low. */
  caution: string | null;
  units: { id: string; text: string | null; resolution: Resolution }[];
  conventions: { coefficient: Coefficient; label: string; cite: string; citation: string }[];
  paragraphs: { coefficient: Coefficient; plain: Result; described: Result }[];
  /** For each coefficient that could be tested against the minimum. */
  tested: { coefficient: Coefficient; above: boolean; result: string }[];
}

export type Measure = 'overall' | 'marking' | 'coding';
export type ColumnUse = 'document' | 'coder' | 'code' | 'start' | 'end' | 'text' | 'length';

/** How to read where passages start and stop. */
export interface Positions {
  columns: { kind: 'prism_qda' } | ({ kind: 'chosen' } & Record<ColumnUse, number | null>);
  end_included: boolean;
  /** Full lengths typed for documents. Not a number while what was typed cannot be used. */
  lengths: Record<string, number>;
  all_coded: boolean;
  leave_out: string[];
  settings: Settings;
}

export interface PassagesFound {
  coders: string[];
  documents: Result<{ id: string; end: number; length: number | null }[]>;
}

export interface PassageValue {
  measure: Measure;
  value: number | null;
  undefined_because: string | null;
  bootstrap: Interval | null;
  undefined_resamples: number;
}

export interface PassageOutcome {
  report: {
    coders: string[];
    codes: string[];
    documents: { id: string; length: number; length_given: boolean; coders: number[]; value: number | null }[];
    compared: number;
    passages: number;
    overlaps: number;
    joined: number;
    same: number;
    values: PassageValue[];
    by_code: { code: number; passages: number[]; value: number | null; bootstrap: Interval | null }[];
    pairs: { first: number; second: number; documents: number; values: (number | null)[] }[];
    /** Codes are empty where a coder marked nothing, and null where the coder did not code the document. */
    differences: { document: number; codes: (number[] | null)[] }[];
  };
  places: { from: string; to: string; text: string | null }[];
  paragraph: Result;
  reference: string;
  tested: ({ above: boolean; result: string } | null)[];
}

export interface KeepPassages {
  details: Details;
  positions: Positions;
}

export interface OpenedPassages {
  file: OpenedTable;
  positions: Positions;
  outcome: PassageOutcome;
}
