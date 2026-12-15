import { describe, expect, it } from 'vite-plus/test';
import lexicon from '../../../lexicons/at/isnot/review.json';
import { labels, typeLabel } from './subjectType';

describe('typeLabel', () => {
  it('has a label for every type the lexicon knows', () => {
    const { knownValues } = lexicon.defs.subject.properties.type;
    expect(Object.keys(labels).sort()).toEqual([...knownValues].sort());
  });

  it('reads an unknown type as itself, spaced', () => {
    expect(typeLabel('board-game')).toBe('board game');
  });

  it('is not fooled by inherited object keys', () => {
    expect(typeLabel('constructor')).toBe('constructor');
  });
});
