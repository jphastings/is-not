# @is-not/sentence

## 0.6.0

### Minor Changes

- a4da8af: Reviews written in Spanish (`es`, including regional tags like `es-MX`) now read as Spanish sentences. Locales can set `nor` to join negated adjectives the way Spanish does ("no es aburrido, complejo ni malo").

## 0.5.1

### Patch Changes

- 000195a: A reviewer with no known handle reads as "Somebody" instead of "@" with nothing after it.

## 0.5.0

### Minor Changes

- 30cd15f: Direction 0 reads "may be" in English instead of "???".

## 0.4.0

### Minor Changes

- 5bcfd0b: Tags within a direction read alphabetically, and `sortTags` gives the same order (most positive first, then alphabetical) for showing tags anywhere else.

## 0.3.0

### Minor Changes

- cd07193: Adjectives in a negative group are joined with "or": "is not bad, complex, or boring".

## 0.2.0

### Minor Changes

- fc9bcb2: First release: reviewSentence, sentenceText and sentenceHTML with English messages.
