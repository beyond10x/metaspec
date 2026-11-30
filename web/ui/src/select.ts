import type {KeyboardEvent} from 'react';
import type {Selection, SelectionRef, SelectProps} from './types.js';

/** The select mode of a view: how it tells the host what was selected, and what the host has selected. */
export interface Select {
  emit(selection: Selection): void;
  /** Whether `selected` names any id a click on the element emits: its own, a link it stands for or a member (D453, D459). */
  on(selection: Selection): boolean;
}

/** The select mode the props ask for, or undefined in the default mode navigate. */
export function selectMode({interaction, onSelect, selected}: SelectProps): Select | undefined {
  if (interaction !== 'select') return undefined;
  const key = (kind: SelectionRef['kind'], id: string) => `${kind}\n${id}`;
  const on = new Set((selected ?? []).map((r) => key(r.kind, r.id)));
  return {
    emit: (selection) => onSelect?.(selection),
    on: (s) => [s.id, ...(s.links ?? []), ...(s.members ?? [])].some((id) => on.has(key(s.kind, id))),
  };
}

/** A part, with the parts a group box stands for. */
export function part(id: string, members?: string[]): Selection {
  return members && members.length > 0 ? {kind: 'part', id, members} : {kind: 'part', id};
}

/** A link, with the links a rolled-up edge or badge stands for. */
export function link(id: string, links?: string[]): Selection {
  return links && links.length > 0 ? {kind: 'link', id, links} : {kind: 'link', id};
}

/**
 * The attributes that make an element of a drawing one button that selects `selection`: a click,
 * Enter or Space. A held key emits once: its repeated keydowns are ignored, and still
 * default-prevented, so a held Space does not scroll the page (D458). `tabIndex` is -1 for a
 * stop that is not the drawing's one tab stop (D523).
 */
export function selectable(select: Select, selection: Selection, tabIndex = 0) {
  return {
    role: 'button',
    tabIndex,
    'aria-pressed': select.on(selection),
    onClick: () => select.emit(selection),
    onKeyDown: (e: KeyboardEvent) => {
      if (e.key !== 'Enter' && e.key !== ' ') return;
      e.preventDefault();
      if (!e.repeat) select.emit(selection);
    },
  };
}
