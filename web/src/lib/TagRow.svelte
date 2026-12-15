<script lang="ts">
  import type { Tag } from '@is-not/lenses';
  import { m } from '$lib/paraglide/messages.js';
  import { getLocale, type Locale } from '$lib/paraglide/runtime.js';
  import ClearButton from '$lib/ClearButton.svelte';

  let {
    tag,
    onRemove,
    separator = null,
    onnext,
    sole = false,
    nextEmpty = false,
    locale = getLocale(),
  }: {
    tag: Tag;
    onRemove?: () => void;
    /** What joins this tag to the next: a comma, or the final "and". */
    separator?: 'comma' | 'and' | null;
    /** Tab out of the last, filled-in adjective: adds another tag instead of leaving the sentence. */
    onnext?: () => void;
    /** The only tag in the sentence: its direction word stays green, as if this were the only opinion. */
    sole?: boolean;
    /** The next tag's adjective is still empty: the "and" joining to it reads as part of that unfilled prompt too. */
    nextEmpty?: boolean;
    /** The language of the sentence this row sits in, which is the review's, not necessarily the page's. */
    locale?: Locale;
  } = $props();

  const directions = [
    { value: 2, label: () => m.dir_2({}, { locale }) },
    { value: 1, label: () => m.dir_1({}, { locale }) },
    { value: 0, label: () => m.dir_0({}, { locale }) },
    { value: -1, label: () => m.dir_m1({}, { locale }) },
    { value: -2, label: () => m.dir_m2({}, { locale }) },
  ];

  // The clear button only earns its place once the adjective is done, not
  // while it's still being typed: blurred and non-empty. A tag that arrives
  // filled in (an existing review being edited) is already done.
  // svelte-ignore state_referenced_locally
  let touched = $state(tag.adjective.trim() !== '');
  const complete = $derived(touched && tag.adjective.trim() !== '');

  // Whitespace in an adjective usually means someone typed a whole phrase
  // instead of one word; nudge them while they're still in the field, and
  // keep the colour after they leave so the hint doesn't just vanish.
  let focused = $state(false);
  const hasSpace = $derived(/\s/.test(tag.adjective.trim()));
  const softDirection = $derived(!sole && tag.adjective.trim() === '');
  const uid = $props.id();
  let notePopover = $state<HTMLDivElement>();
  $effect(() => {
    notePopover?.togglePopover(focused && hasSpace);
  });

  // The fields are textareas so long adjectives wrap with the sentence, but a
  // review is one line: Enter submits rather than breaking it.
  function onkeydown(event: KeyboardEvent) {
    if (event.key === 'Enter') {
      event.preventDefault();
      (event.currentTarget as HTMLElement).closest('form')?.requestSubmit();
    } else if (event.key === 'Tab' && !event.shiftKey && onnext) {
      event.preventDefault();
      onnext();
    }
  }
</script>

<li>
  <span
    class="autosize direction"
    class:unfilled={softDirection}
    data-value={directions.find((d) => d.value === tag.direction)?.label()}
  >
    <select bind:value={tag.direction} aria-label={m.dir_1({}, { locale })}>
      {#each directions as direction (direction.value)}
        <option value={direction.value}>{direction.label()}</option>
      {/each}
    </select>
  </span>
  <span
    class="autosize adjective"
    data-value={tag.adjective || m.adjective_placeholder({}, { locale })}
    style:anchor-name={`--adjective-${uid}`}
  >
    <textarea
      bind:value={tag.adjective}
      rows="1"
      {onkeydown}
      onfocus={() => {
        touched = false;
        focused = true;
      }}
      onblur={() => {
        touched = true;
        focused = false;
      }}
      class:space-warning={hasSpace}
      placeholder={m.adjective_placeholder({}, { locale })}
      aria-label={m.adjective_placeholder({}, { locale })}
      autocapitalize="none"
    ></textarea>
    {#if complete && onRemove}
      <ClearButton label={m.remove()} onclick={onRemove} />
    {/if}
    <div
      bind:this={notePopover}
      popover="manual"
      role="note"
      class="adjective-note"
      style:position-anchor={`--adjective-${uid}`}
    >
      {m.adjective_space_note()}
    </div>
  </span>{#if separator === 'comma'}<span class="comma">,</span>{' '}{/if}
  {#if separator === 'and'}{' '}<span class="conj" class:unfilled={nextEmpty}>{m.and({}, { locale })}</span>{' '}{/if}
</li>

<style>
  li {
    display: inline;
    list-style: none;
    margin: 0;
    padding: 0;
  }

  /* Inputs grow with what is typed: the ::after twin sets the width. */
  .autosize {
    display: inline-grid;
    max-width: 100%;
    position: relative;
    vertical-align: baseline;
  }

  .autosize::after,
  .autosize textarea,
  .autosize select {
    grid-area: 1 / 1;
    font: inherit;
    letter-spacing: inherit;
  }

  /* The hidden twin alone sets the box: a form control's intrinsic height and
     width differ per browser (Firefox sizes inputs taller than the same text),
     which would tilt the rules out of line. */
  .autosize::after {
    /* A zero-width space, not a real one: the twin must never be an empty box
       (it alone sets the height), but a trailing space would widen it and the
       rule would run on past the word. */
    content: attr(data-value) '\200b';
    visibility: hidden;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .autosize textarea,
  .autosize select {
    position: absolute;
    inset: 0;
    width: 100%;
    min-width: 0;
  }

  .autosize textarea {
    resize: none;
    overflow: hidden;
    text-align: inherit;
  }

  textarea,
  select {
    font: inherit;
    letter-spacing: inherit;
    color: inherit;
    background: none;
    border: 0;
    padding: 0;
  }

  textarea::placeholder {
    color: var(--ink-soft);
  }

  select {
    appearance: none;
    cursor: pointer;
    color: var(--direction-ink);
  }

  /* Soft until an adjective gives the direction word something to modify. */
  .direction.unfilled select {
    color: var(--ink-soft);
  }

  .adjective textarea {
    color: var(--adjective-ink);
    text-decoration: underline;
    text-decoration-thickness: 0.07em;
    text-underline-offset: 0.15em;
  }

  /* A multi-word adjective stays rust even after blur, so the nudge doesn't
     just vanish once the popover does. */
  .adjective textarea.space-warning {
    color: var(--rust);
  }

  .adjective-note {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    background: var(--paper);
    border: 1px solid var(--rust-tint);
    border-radius: 8px;
    box-shadow: var(--shadow);
    font-family: var(--font-body);
    font-size: var(--step--1);
    color: var(--ink);
    max-width: 16rem;
  }

  @supports (anchor-name: --a) {
    .adjective-note {
      position: absolute;
      position-area: bottom;
      position-try-fallbacks: flip-block;
      margin-top: var(--space-2);
    }
  }

  /* Keyboard focus needs its own visible indicator now nothing else marks the
     field: an underline, not the default outline, which would draw a box
     around a word and break the sentence. */
  li :is(textarea, select):focus-visible {
    outline: none;
    text-decoration: underline;
    text-decoration-color: currentColor;
    text-decoration-thickness: 0.08em;
    text-underline-offset: 0.15em;
  }

  /* Glued to the adjective's box — no whitespace before it in the markup — so a
     wrapped line can never start with the comma. */
  .comma {
    margin: 0;
  }

  /* `font: inherit` carries the font shorthand's own line-height, not the one
     the sentence cascades, so a field's box was the font's line-height while
     the words beside it are as tall as the font's real metrics: every field
     rode ~9px high, and a wrapped line staggered. `normal` is those metrics.
     Last in the sheet because every `font` shorthand above resets it. */
  .autosize::after,
  .autosize textarea,
  .autosize select {
    line-height: normal;
  }
  /* The grammar holding the sentence together, set apart from the parts that
     carry the opinion. Baloo 2 has no italic face, so this is synthesised. */
  .comma,
  .conj {
    font-style: italic;
  }

  /* The "and" joining into an empty tag reads as part of the same unfilled
     prompt, not a finished piece of grammar. */
  .conj.unfilled {
    color: var(--ink-soft);
  }
</style>
