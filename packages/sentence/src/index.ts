import { en } from './locales/en.ts';
import { es } from './locales/es.ts';

export type Direction = -2 | -1 | 0 | 1 | 2;
export type Tag = { direction: Direction; adjective: string };
export type Review = {
  subject: { uri: string; title: string };
  tags: Tag[];
  locale?: string;
};
export type Who = { handle: string; did: string; self?: boolean };
export type SentenceOptions = {
  locale?: string;
  localeMode?: 'fallback' | 'override';
  who?: Who;
};
export type Part =
  | { kind: 'text'; text: string }
  | { kind: 'who'; text: string; did: string }
  | { kind: 'subject'; text: string; uri: string }
  | { kind: 'direction'; text: string; direction: Direction }
  | { kind: 'adjective'; text: string; adjective: string; direction: Direction };
export type Messages = {
  thinks: string;
  self: string;
  selfThinks: string;
  somebody: string;
  /** Replaces the final separator of a negative group ("no es a, b ni c"), where the locale's disjunction can't say it. */
  nor?: string;
  directions: Record<'2' | '1' | '0' | '-1' | '-2', string>;
};

const locales: Record<string, Messages> = { en, es };
// Neutral (0) sits between positive and negative, matching a strength scale.
const order: Direction[] = [2, 1, 0, -1, -2];

export function resolveLocale(
  reviewLocale: string | undefined,
  options: SentenceOptions = {},
): string {
  const candidates =
    options.localeMode === 'override' ? [options.locale] : [reviewLocale, options.locale];
  for (const candidate of candidates) {
    if (!candidate) continue;
    const tag = candidate.toLowerCase();
    if (locales[tag]) return tag;
    const language = tag.split('-')[0];
    if (locales[language]) return language;
  }
  return 'en';
}

/** Adds or replaces the messages for a locale (a BCP 47 tag, matched case-insensitively). */
export function registerLocale(tag: string, messages: Messages): void {
  locales[tag.toLowerCase()] = messages;
}

/** Most positive first, then alphabetically: the order a review's tags are shown in. */
export function sortTags<T extends { direction: number; adjective: string }>(tags: T[]): T[] {
  return tags.toSorted(
    (a, b) => b.direction - a.direction || a.adjective.localeCompare(b.adjective),
  );
}

export function reviewSentence(review: Review, options: SentenceOptions = {}): Part[] {
  const locale = resolveLocale(review.locale, options);
  const m = locales[locale];
  const list = new Intl.ListFormat(locale, { type: 'conjunction' });
  const disjunctionList = new Intl.ListFormat(locale, { type: 'disjunction' });
  const parts: Part[] = [];

  if (options.who) {
    const { handle, did, self } = options.who;
    parts.push(
      { kind: 'who', text: self ? m.self : handle ? `@${handle}` : m.somebody, did },
      { kind: 'text', text: ` ${self ? m.selfThinks : m.thinks} ` },
    );
  }
  parts.push(
    { kind: 'subject', text: review.subject.title, uri: review.subject.uri },
    { kind: 'text', text: ' ' },
  );

  const sorted = sortTags(review.tags);
  const groups = order
    .map((direction) => ({ direction, tags: sorted.filter((t) => t.direction === direction) }))
    .filter((g) => g.tags.length > 0)
    .map(({ direction, tags }): Part[] => [
      {
        kind: 'direction',
        text: m.directions[String(direction) as keyof Messages['directions']],
        direction,
      },
      { kind: 'text', text: ' ' },
      ...joinParts(
        direction < 0 ? disjunctionList : list,
        tags.map(
          (t) =>
            ({ kind: 'adjective', text: t.adjective, adjective: t.adjective, direction }) as Part,
        ),
        direction < 0 ? m.nor : undefined,
      ),
    ]);
  parts.push(...joinParts(list, groups));
  return parts;
}

// Uses the locale's list formatting ("a, b and c") while keeping every item a typed part.
// The real text goes in, not indices, because some locales pick the separator from the
// neighbouring word (Spanish "y" becomes "e" before "interesante").
function joinParts(list: Intl.ListFormat, items: (Part | Part[])[], nor?: string): Part[] {
  const texts = items.map((item) =>
    (Array.isArray(item) ? item : [item]).map((p) => p.text).join(''),
  );
  const pieces = list.formatToParts(texts);
  const lastSeparator = pieces.findLastIndex((p) => p.type === 'literal');
  const out: Part[] = [];
  let i = 0;
  pieces.forEach((piece, n) => {
    if (piece.type === 'element') {
      const item = items[i++];
      out.push(...(Array.isArray(item) ? item : [item]));
    } else {
      out.push({ kind: 'text', text: nor && n === lastSeparator ? ` ${nor} ` : piece.value });
    }
  });
  return out;
}

export function sentenceText(parts: Part[]): string {
  return parts.map((p) => p.text).join('');
}

export type Wrap = Partial<Record<Part['kind'], (html: string, part: Part) => string>>;

export function sentenceHTML(parts: Part[], wrap: Wrap = {}): string {
  return parts
    .map((part) => {
      const html = escape(part.text);
      const fn = wrap[part.kind];
      return fn ? fn(html, part) : html;
    })
    .join('');
}

function escape(text: string): string {
  return text.replace(
    /[&<>"']/g,
    (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!,
  );
}
