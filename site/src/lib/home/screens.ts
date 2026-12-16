/** The film needs a visitor who likes movement. The rest depends on the machine, not on the size of the window. */
export const FILM = '(prefers-reduced-motion: no-preference)';

/* The style sheets of the home page follow the same three conditions. */

/** A finger scrolls: shorter scenes, and a lighter drawing. */
export const TOUCH = '(pointer: coarse)';
/** A phone held sideways, or a very low window: the words beside the picture. */
export const BESIDE = '(max-height: 34rem) and (min-aspect-ratio: 5/4)';
/** The ring of the opening holds the headline alone; the other words are around it. */
export const STACKED = `(max-width: 44rem), ${BESIDE}`;
