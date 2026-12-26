import assert from 'node:assert/strict';
import { test } from 'node:test';
import { assign, columnsFrom, rolesOf } from './roles';
import type { Mapping, Pair, Report } from './types';
import { commonest, explainWarning, leading, num, percent } from './words';

const mapping = { layout: { kind: 'matrix', coders: [2, 3] }, unit: 0, text: 1 } as Mapping;

test('roles and columns say the same thing', () => {
  const roles = rolesOf(mapping, 5);
  assert.deepEqual(roles, ['unit', 'text', 'ratings', 'ratings', 'none']);
  assert.deepEqual(columnsFrom(roles, 'matrix'), { layout: { kind: 'matrix', coders: [2, 3] }, unit: 0, text: 1 });
});

test('a role that only one column can hold moves', () => {
  assert.deepEqual(assign(['unit', 'ratings', 'ratings'], 'matrix', 1, 'unit'), ['none', 'unit', 'ratings']);
  assert.deepEqual(assign(['unit', 'none', 'ratings'], 'matrix', 1, 'ratings'), ['unit', 'ratings', 'ratings']);
  assert.deepEqual(assign(['unit', 'coder', 'ratings', 'none'], 'long', 3, 'ratings'), ['unit', 'coder', 'none', 'ratings']);
});

test('what is still missing is said', () => {
  assert.match(columnsFrom(['unit', 'ratings'], 'matrix') as string, /at least two/);
  assert.match(columnsFrom(['unit', 'ratings', 'none'], 'long') as string, /coder's name/);
});

test('numbers read the same everywhere', () => {
  assert.deepEqual([num(0.74342), num(-0.05), num(-0.0001), num(null), percent(0.762)], ['0.743', '−0.050', '0.000', 'Undefined', '76.2%']);
});

test('leading coefficients suit the data', () => {
  assert.deepEqual(leading('nominal', 3), ['krippendorff_alpha', 'fleiss_kappa']);
  assert.deepEqual(leading('ordinal', 3), ['krippendorff_alpha']);
  assert.ok(leading('ordinal', 2).includes('kappa_quadratic'));
});

test('the commonest mix-up and the warning are put in words', () => {
  assert.deepEqual(commonest({ confusion: [[9, 1], [3, 9]] } as Pair), { first: 1, second: 0, units: 3 });
  assert.equal(commonest({ confusion: [[9, 0], [0, 9]] } as Pair), null);
  const r = { categories: ['a', 'b'], warning: { percent_agreement: 0.92, low: ['cohen_kappa', 'krippendorff_alpha'], largest_category: 0, largest_share: 0.94, coder_bias: 0, causes: ['skewed_categories'] } } as unknown as Report;
  assert.match(explainWarning(r)!, /92\.0%, but Cohen's kappa and Krippendorff's alpha are low\. "a" holds 94\.0%/);
});
