import assert from 'node:assert/strict';
import { test } from 'node:test';
import { problemWith } from './Passages';
import { assign, columnsFrom, rolesOf } from './roles';
import type { Mapping, Pair, Positions, Report } from './types';
import { asFileName, commonest, leading, lookAlikes, num, orderUnchecked, percent, sharesFrom, sharesIn, signed, today, unknown, weakest } from './words';

const mapping = { layout: { kind: 'matrix', coders: [2, 3] }, unit: 0, text: 1, agreed: null, reason: null } as Mapping;

test('roles and columns say the same thing', () => {
  const roles = rolesOf(mapping, 5);
  assert.deepEqual(roles, ['unit', 'text', 'ratings', 'ratings', 'none']);
  assert.deepEqual(columnsFrom(roles, 'matrix'), { layout: { kind: 'matrix', coders: [2, 3] }, unit: 0, text: 1, agreed: null, reason: null });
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
  assert.deepEqual(leading('nominal', 3), ['krippendorff_alpha', 'fleiss_kappa', 'gwet_ac1']);
  assert.deepEqual(leading('ordinal', 3), ['krippendorff_alpha', 'gwet_ac2_linear', 'gwet_ac2_quadratic']);
  assert.ok(leading('ordinal', 2).includes('kappa_quadratic'));
  assert.ok(leading('interval', 2).includes('icc2k'));
});

test('the commonest mix-up is found', () => {
  assert.deepEqual(commonest({ confusion: [[9, 1], [3, 9]] } as Pair), { first: 1, second: 0, units: 3 });
  assert.equal(commonest({ confusion: [[9, 0], [0, 9]] } as Pair), null);
});

test('a saved file of agreed codes keeps its two columns', () => {
  const m = { ...mapping, agreed: 4, reason: 5 } as Mapping;
  const roles = rolesOf(m, 6);
  assert.deepEqual(roles.slice(4), ['agreed', 'reason']);
  assert.deepEqual(columnsFrom(roles, 'matrix'), { layout: m.layout, unit: 0, text: 1, agreed: 4, reason: 5 });
});

test('shares go from the data to the planner and back', () => {
  const r = { by_category: [{ category: 0, ratings: 60, alpha: 0.5 }, { category: 1, ratings: 30, alpha: 0.4 }, { category: 2, ratings: 0, alpha: null }] } as unknown as Report;
  assert.equal(sharesIn(r), '66.7, 33.3');
  assert.deepEqual(sharesFrom('60%, 30, 10,'), [0.6, 0.3, 0.1]);
  assert.equal(sharesFrom('60, x'), null);
  assert.equal(weakest(r)!.category, 1);
  assert.equal(weakest({ by_category: [{ alpha: 0.4 }, { alpha: 0.4 }] } as Report), null);
});

test('several codes on a unit', () => {
  assert.deepEqual(leading('nominal', 2, true), ['alpha_masi', 'alpha_jaccard']);
  assert.deepEqual(unknown('Cost; Acess;', ['Access', 'Cost']), ['Acess']);
  assert.equal(sharesIn({ several: true, by_category: [{ ratings: 3 }, { ratings: 4 }] } as Report), null);
  assert.deepEqual(columnsFrom([], 'prism_qda', true), { layout: { kind: 'prism_qda', overlapping: true }, unit: null, text: null, agreed: null, reason: null });
});

test('changes carry their sign and days sort as text', () => {
  assert.deepEqual([signed(0.2144), signed(-0.05), signed(0.0001), signed(0)], ['+0.214', '−0.050', '0.000', '0.000']);
  assert.match(today(), /^\d{4}-\d\d-\d\d$/);
});

test('passages need their columns, usable lengths and a usable minimum', () => {
  const columns = { kind: 'chosen', document: null, coder: 0, code: 1, start: 2, end: 3, text: null, length: null } as const;
  const p = { columns, lengths: {}, settings: {} } as unknown as Positions;
  assert.equal(problemWith(p), null);
  assert.match(problemWith({ ...p, columns: { ...columns, end: null } })!, /starts and ends/);
  assert.match(problemWith({ ...p, lengths: { A: 9, B: NaN } })!, /length of B/);
  assert.match(problemWith({ ...p, settings: { ...p.settings, minimum: NaN } })!, /minimum/);
});

test('a suggested file name never leads to a folder', () => {
  assert.equal(asFileName('student comments', 'Data'), 'student comments');
  for (const name of ['\\\\host\\share\\x', '//host/share/x', 'C:\\x', '..\\..\\x', 'a\u0000b']) assert.doesNotMatch(asFileName(name, 'Data'), /[\\/:\u0000]/);
  assert.equal(asFileName('\\\\', 'Data'), 'Data');
});

test('codes that look alike are grouped', () => {
  assert.deepEqual(lookAlikes(['Cost', 'cost', 'Time', 'Extra  help', 'extra help']), [['Cost', 'cost'], ['Extra  help', 'extra help']]);
  assert.deepEqual(lookAlikes(['Cost', 'Costs']), []);
});

test('an ordinal scale of words waits until its order is checked', () => {
  const scale = { level: 'ordinal', categories: ['High', 'Low', 'Medium'], orderChecked: false };
  assert.ok(orderUnchecked(scale));
  assert.ok(!orderUnchecked({ ...scale, orderChecked: true }));
  assert.ok(!orderUnchecked({ ...scale, level: 'nominal' }));
  assert.ok(!orderUnchecked({ ...scale, categories: ['1', '2', '10'] }));
  assert.ok(!orderUnchecked({ ...scale, categories: ['High', 'Low'] }));
});
