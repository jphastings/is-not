import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vite-plus/test';
import { paraglideMiddleware } from '$lib/paraglide/server';

const dir = join(import.meta.dirname, '..', '..', 'messages');
const load = (file: string): Record<string, string> =>
  Object.fromEntries(
    Object.entries(JSON.parse(readFileSync(join(dir, file), 'utf8'))).filter(
      ([key]) => key !== '$schema',
    ) as [string, string][],
  );
const placeholders = (text: string) => [...text.matchAll(/\{(\w+)\}/g)].map((x) => x[1]).sort();

const english = load('en.json');
describe.each(readdirSync(dir).filter((f) => f !== 'en.json'))('%s', (file) => {
  const catalogue = load(file);

  it('has exactly the keys of en.json', () => {
    expect(Object.keys(catalogue).sort()).toEqual(Object.keys(english).sort());
  });

  it('uses the same placeholders per key', () => {
    for (const [key, text] of Object.entries(catalogue)) {
      expect(placeholders(text), key).toEqual(placeholders(english[key] ?? ''));
    }
  });
});

it("follows the browser's language, whatever locale cookie an earlier visit left", async () => {
  const headers = { 'accept-language': 'es-MX', cookie: 'PARAGLIDE_LOCALE=en' };
  const response = await paraglideMiddleware(
    new Request('http://localhost/', { headers }),
    ({ locale }) => new Response(locale),
  );
  expect(await response.text()).toBe('es');
});
