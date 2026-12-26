// Each column has one role; together the roles say how to read the file.

import type { Layout, Mapping } from './types';

export type Role = 'none' | 'unit' | 'text' | 'ratings' | 'coder' | 'agreed' | 'reason';
export type Shape = Layout['kind'];

export const ROLES: Record<Exclude<Shape, 'prism_qda'>, { role: Role; name: string }[]> = {
  matrix: [
    { role: 'ratings', name: "Coder ratings" },
    { role: 'unit', name: 'Unit name' },
    { role: 'text', name: 'Unit text' },
    { role: 'agreed', name: 'Agreed code' },
    { role: 'reason', name: 'Reason for agreed code' },
    { role: 'none', name: 'Not used' },
  ],
  long: [
    { role: 'unit', name: 'Unit name' },
    { role: 'coder', name: "Coder's name" },
    { role: 'ratings', name: 'Rating' },
    { role: 'text', name: 'Unit text' },
    { role: 'none', name: 'Not used' },
  ],
};

export function rolesOf(m: Mapping, columns: number): Role[] {
  return Array.from({ length: columns }, (_, j) => {
    if (m.unit === j) return 'unit';
    if (m.text === j) return 'text';
    if (m.layout.kind === 'matrix' && m.agreed === j) return 'agreed';
    if (m.layout.kind === 'matrix' && m.reason === j) return 'reason';
    if (m.layout.kind === 'matrix') return m.layout.coders.includes(j) ? 'ratings' : 'none';
    if (m.layout.kind === 'prism_qda') return 'none';
    return m.layout.coder === j ? 'coder' : m.layout.rating === j ? 'ratings' : 'none';
  });
}

/** Gives column `j` a role. Only a matrix's ratings may be held by several columns; any other role leaves its old column. */
export function assign(roles: Role[], shape: Shape, j: number, role: Role): Role[] {
  const shared = role === 'none' || (role === 'ratings' && shape === 'matrix');
  return roles.map((r, i) => (i === j ? role : r === role && !shared ? 'none' : r));
}

/** The roles as columns, or a sentence saying what is still to be chosen. */
export function columnsFrom(roles: Role[], shape: Shape, overlapping = false): Pick<Mapping, 'layout' | 'unit' | 'text' | 'agreed' | 'reason'> | string {
  if (shape === 'prism_qda') return { layout: { kind: shape, overlapping }, unit: null, text: null, agreed: null, reason: null };
  const at = (r: Role) => {
    const j = roles.indexOf(r);
    return j < 0 ? null : j;
  };
  const [unit, text, coder, rating] = [at('unit'), at('text'), at('coder'), at('ratings')];
  if (shape === 'matrix') {
    const coders = roles.flatMap((r, j) => (r === 'ratings' ? [j] : []));
    return coders.length < 2 ? "Choose at least two columns that hold a coder's ratings." : { layout: { kind: 'matrix', coders }, unit, text, agreed: at('agreed'), reason: at('reason') };
  }
  if (unit === null || coder === null || rating === null) return "Choose the columns that hold the unit name, the coder's name and the rating.";
  return { layout: { kind: 'long', coder, rating }, unit, text, agreed: null, reason: null };
}
